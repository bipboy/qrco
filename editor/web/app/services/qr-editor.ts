import { action } from '@ember/object';
import type Owner from '@ember/owner';
import Service, { service } from '@ember/service';
import { tracked } from '@glimmer/tracking';
import type { IntlService } from 'ember-intl';
import type { CustomFinderPattern } from 'showcase/types/marker-editor';
import { contentToText } from 'showcase/utils/content-to-text';
import { loadQrWasm, type QrWasmModule } from 'showcase/utils/qr-wasm';
import { createActor } from 'xstate';
import {
  type QrEditorContext,
  type QrEditorEvent,
  qrEditorMachine,
} from '../mashines/qr-editor';
import type {
  ContentData,
  QrBackgroundSettings,
  QrCenterImageSettings,
  QrFinderSettings,
  QrGenerationSettings,
  QrGradientSettings,
  QrIndividualFinderSettings,
  QrModuleSettings,
  QrRenderSettings,
  QrSettings,
} from '../types/qr-editor';
import { contentList, DEFAULT_QR_SETTINGS } from '../types/qr-editor';
import {
  type ContentComponent,
  contentSchemas,
} from '../utils/content-schemas';

/**
 * Shape of the JSON returned by the WASM `generateRandomDesign` (camelCase keys
 * mirror `qrco_render::design::RandomDesign`). Colors are `oklch(L C H)`
 * strings; shape fields are renderer shape indices.
 */
interface RandomDesign {
  seed: number;
  background: string;
  moduleShape: number;
  moduleCornerRadius: number;
  moduleColor: string;
  finderShape: number;
  finderUseCustomColor: boolean;
  finderOuterColor: string;
  finderInnerColor: string;
  gradientType: 'none' | 'linear' | 'radial';
  gradientColor1: string;
  gradientColor2: string;
  gradientColor3: string;
  gradientUseColor3: boolean;
  gradientRadius: number;
  gradientRadialRatio: number;
  gradientStartAngle: number;
  gradientEndAngle: number;
}

/** Draw a 64-bit seed from the browser CSPRNG for `generateRandomDesign`. */
function randomDesignSeed(): bigint {
  const buf = new BigUint64Array(1);
  crypto.getRandomValues(buf);
  return buf[0] as bigint;
}

export default class QrEditorService extends Service {
  @service declare intl: IntlService;

  // WASM Module Management - initialization is owned by `loadQrWasm`
  // (single `default()` per thread); this flag only mirrors readiness.
  @tracked private wasmReady = false;

  // XState Machine
  private actor = createActor(qrEditorMachine);

  // Settings change subscribers
  private settingsSubscribers: Set<(settings: QrSettings) => void> = new Set();

  // Auto-update timer
  private autoUpdateTimerInterval: number | null = null;
  private autoUpdateTimeout: number | null = null;

  // QR Settings (synced from machine)
  @tracked settings: QrSettings = { ...DEFAULT_QR_SETTINGS };
  @tracked currentContentId: string | null = '1';
  @tracked contentData: Record<string, unknown> = {
    '1': { url: 'https://bipboys.com' },
  };
  @tracked isGenerating = false;
  @tracked error: string | null = null;
  @tracked validationErrors: Record<string, string> | null = null;
  @tracked uploadProgress = 0;
  @tracked hasGeneratedQr = false;
  @tracked contentChanged = false;
  @tracked autoUpdateCountdown = 0;
  @tracked wasmInitialized = false;
  @tracked forceValidation = false;
  @tracked contentIsValid = false;
  @tracked qrDataUrl: string | null = null;
  @tracked lastGeneratedBlob: Blob | null = null;

  /**
   * Active editor surface. `marker` swaps the QR editor for the custom
   * finder-marker editor (its own machine/service); the QR session state is
   * untouched while in marker mode. Toggled by flag, not a route, so the
   * editing session is preserved across the switch.
   */
  @tracked editorMode: 'qr' | 'marker' = 'qr';

  @action
  enterMarkerMode(): void {
    this.editorMode = 'marker';
  }

  @action
  exitMarkerMode(): void {
    this.editorMode = 'qr';
  }

  /**
   * Drop a custom marker from every finder scope that references it (the global
   * finder and any per-position override). Called when a saved marker is
   * deleted so a render never points at a pattern that no longer exists.
   */
  @action
  forgetFinderCustom(pattern: CustomFinderPattern): void {
    const matches = (a: CustomFinderPattern | null | undefined) => {
      if (!a) return false;
      if (a === pattern) return true;
      if (a.sourceAssetId && pattern.sourceAssetId) {
        return a.sourceAssetId === pattern.sourceAssetId;
      }
      return false;
    };

    if (matches(this.settings.finder.custom)) {
      this.updateFinder({ custom: null });
    }
    const ind = this.settings.individualFinders;
    const positions = ['topLeft', 'topRight', 'bottomLeft'] as const;
    const updates: Partial<QrIndividualFinderSettings> = {};
    for (const position of positions) {
      if (matches(ind[position].custom)) {
        updates[position] = { ...ind[position], custom: null };
      }
    }
    if (Object.keys(updates).length > 0) {
      this.updateIndividualFinders(updates);
    }
  }

  constructor(owner: Owner) {
    super(owner);
    // Start the actor
    this.actor.start();
    // Subscribe to state changes
    this.actor.subscribe((state) => {
      this.syncFromMachine(state.context);
    });
  }

  /**
   * Subscribe to machine state changes
   * Returns unsubscribe function
   */
  @action
  subscribeToMachineState(
    callback: (context: QrEditorContext) => void
  ): () => void {
    const subscription = this.actor.subscribe((state) => {
      callback(state.context);
    });
    return () => subscription.unsubscribe();
  }
  @action
  subscribeToSettings(callback: (settings: QrSettings) => void): () => void {
    this.settingsSubscribers.add(callback);
    // Immediately call with current settings
    callback(this.settings);

    // Return unsubscribe function
    return () => {
      this.settingsSubscribers.delete(callback);
    };
  }

  /**
   * Notify all subscribers about settings change
   */
  private notifySettingsSubscribers(): void {
    this.settingsSubscribers.forEach((callback) => {
      callback(this.settings);
    });
  }

  /**
   * Sync context from machine to tracked properties
   */
  private syncFromMachine(context: QrEditorContext): void {
    // Check if settings changed
    const settingsChanged =
      JSON.stringify(context.settings) !== JSON.stringify(this.settings);

    this.settings = context.settings;
    this.currentContentId = context.currentContentId;
    this.contentData = context.contentData;
    this.isGenerating = context.isGenerating;
    this.error = context.error;
    this.validationErrors = context.validationErrors ?? null;
    this.uploadProgress = context.uploadProgress;
    this.hasGeneratedQr = context.hasGeneratedQr;
    this.contentChanged = context.contentChanged;
    this.wasmInitialized = context.wasmInitialized;

    // Trigger force validation when validation errors appear from machine
    const newValidationErrors = context.validationErrors ?? null;
    if (newValidationErrors && Object.keys(newValidationErrors).length > 0) {
      this.triggerForceValidation();
    }

    // Manage auto-update timer based on contentChanged flag
    this.manageAutoUpdateTimer();

    // Notify subscribers if settings changed
    if (settingsChanged) {
      this.notifySettingsSubscribers();
    }
  }

  /**
   * Send event to machine
   */
  @action
  sendEvent(event: QrEditorEvent): void {
    this.actor.send(event);
  }

  /**
   * Initialize the QR WASM module (call once at app startup). Delegates to the
   * shared single-owner loader so `default()` runs exactly once per thread.
   */
  async initialize(): Promise<void> {
    await loadQrWasm();
    this.wasmReady = true;
  }

  /**
   * Ensure the WASM module is initialized and return its namespace. Used by
   * the render engine callers (display, export, thumbnail).
   */
  async loadWasm(): Promise<QrWasmModule> {
    const wasm = await loadQrWasm();
    this.wasmReady = true;
    return wasm;
  }

  /**
   * Check if WASM module is initialized
   */
  get isInitialized(): boolean {
    return this.wasmReady;
  }

  // QR Settings Update Methods
  @action
  updateGeneration(updates: Partial<QrGenerationSettings>): void {
    this.sendEvent({ type: 'UPDATE_GENERATION', updates });
  }

  @action
  updateRender(updates: Partial<QrRenderSettings>): void {
    this.sendEvent({ type: 'UPDATE_RENDER', updates });
  }

  @action
  updateBackground(updates: Partial<QrBackgroundSettings>): void {
    this.sendEvent({ type: 'UPDATE_BACKGROUND', updates });
  }

  @action
  updateModule(updates: Partial<QrModuleSettings>): void {
    this.sendEvent({ type: 'UPDATE_MODULE', updates });
  }

  @action
  updateFinder(updates: Partial<QrFinderSettings>): void {
    this.sendEvent({ type: 'UPDATE_FINDER', updates });
  }

  @action
  updateIndividualFinders(updates: Partial<QrIndividualFinderSettings>): void {
    this.sendEvent({ type: 'UPDATE_INDIVIDUAL_FINDERS', updates });
  }

  @action
  updateGradient(updates: Partial<QrGradientSettings>): void {
    this.sendEvent({ type: 'UPDATE_GRADIENT', updates });
  }

  @action
  updateCenterImage(updates: Partial<QrCenterImageSettings>): void {
    this.sendEvent({ type: 'UPDATE_CENTER_IMAGE', updates });
  }

  // Public API - Send events to machine
  @action
  selectContent(contentId: string): void {
    this.sendEvent({ type: 'SELECT_CONTENT', contentId });
  }

  @action
  updateContentData(data: unknown): void {
    this.sendEvent({
      type: 'UPDATE_CONTENT',
      data: data as ContentData,
    });
  }

  @action
  async generateRandomDesign(): Promise<void> {
    // Design generation lives in Rust/WASM (qrco_render::design): it runs a
    // harmony-based palette search and curated shape pairing, returning a
    // JSON `RandomDesign`. We only seed it (browser CSPRNG) and map the
    // result onto `QrSettings` - no color math in JS anymore.
    const wasm = await this.loadWasm();
    const seed = randomDesignSeed();
    const design = JSON.parse(wasm.generateRandomDesign(seed)) as RandomDesign;

    this.sendEvent({
      type: 'UPDATE_RANDOM_DESIGN',
      settings: this.randomDesignToSettings(design),
    });
  }

  /**
   * Merge a WASM-generated `RandomDesign` onto the current settings.
   *
   * Generation/render/individual-finder/center-image settings are preserved;
   * when no gradient is chosen the previous gradient colors are kept (so
   * toggling a gradient back on later still shows the last palette).
   */
  private randomDesignToSettings(d: RandomDesign): QrSettings {
    const hasGradient = d.gradientType !== 'none';
    return {
      ...this.settings,
      background: {
        color: d.background,
      },
      module: {
        ...this.settings.module,
        shape: d.moduleShape,
        cornerRadius: d.moduleCornerRadius,
        color: d.moduleColor,
      },
      finder: {
        ...this.settings.finder,
        shape: d.finderShape,
        useCustomColor: d.finderUseCustomColor,
        outerColor: d.finderUseCustomColor ? d.finderOuterColor : d.moduleColor,
        innerColor: d.finderUseCustomColor ? d.finderInnerColor : d.moduleColor,
      },
      gradient: {
        ...this.settings.gradient,
        type: d.gradientType,
        color1: hasGradient ? d.gradientColor1 : this.settings.gradient.color1,
        color2: hasGradient ? d.gradientColor2 : this.settings.gradient.color2,
        color3: hasGradient ? d.gradientColor3 : this.settings.gradient.color3,
        useColor3: hasGradient && d.gradientUseColor3,
        radius: hasGradient ? d.gradientRadius : this.settings.gradient.radius,
        radialRatio:
          hasGradient && d.gradientType === 'radial'
            ? d.gradientRadialRatio
            : this.settings.gradient.radialRatio,
        startAngle: hasGradient
          ? d.gradientStartAngle
          : this.settings.gradient.startAngle,
        endAngle: hasGradient
          ? d.gradientEndAngle
          : this.settings.gradient.endAngle,
      },
    };
  }

  @action
  reset(): void {
    this.sendEvent({ type: 'RESET' });
  }

  @action
  completeQrGeneration(): void {
    this.sendEvent({ type: 'QR_GENERATED' });
  }

  @action
  failQrGeneration(error: string): void {
    this.sendEvent({ type: 'QR_GENERATION_FAILED', error });
  }

  @action
  failWasmInitialization(error: string): void {
    this.sendEvent({ type: 'WASM_FAILED', error });
  }

  @action
  triggerAutoUpdate(): void {
    this.sendEvent({ type: 'AUTO_UPDATE_TRIGGER' });
  }

  @action
  cancelAutoUpdate(): void {
    this.clearAutoUpdateTimer();
  }

  /**
   * Update content validity state from content components
   */
  @action
  updateContentValidity(
    isValid: boolean,
    _errors: Record<string, string> | null
  ): void {
    this.contentIsValid = isValid;
  }

  /**
   * Update QR data URL and blob after generation
   */
  @action
  updateQrResult(dataUrl: string | null, blob: Blob | null): void {
    if (this.qrDataUrl) {
      URL.revokeObjectURL(this.qrDataUrl);
    }
    this.qrDataUrl = dataUrl;
    this.lastGeneratedBlob = blob;
  }

  /**
   * Clear QR result (on reset)
   */
  @action
  clearQrResult(): void {
    if (this.qrDataUrl) {
      URL.revokeObjectURL(this.qrDataUrl);
    }
    this.qrDataUrl = null;
    this.lastGeneratedBlob = null;
  }

  /**
   * The encoded text for the currently selected content (url, mailto:, …).
   * Derived from `currentContentId` + `contentData`; empty when unset.
   */
  get currentContentText(): string {
    if (!this.currentContentId) return '';
    const data = this.contentData[this.currentContentId] as
      Record<string, unknown> | undefined;
    return contentToText(this.currentContentId, data);
  }

  /**
   * Trigger force validation on content components
   * Sets forceValidation to true, then resets via microtask
   */
  @action
  triggerForceValidation(): void {
    this.forceValidation = true;
    // Reset after render cycle completes (rAF ensures Glimmer has rendered)
    requestAnimationFrame(() => {
      this.forceValidation = false;
    });
  }

  /**
   * Synchronous content validation for timer logic
   * Returns true if content is valid for generation
   */
  private isContentValid(): boolean {
    if (!this.currentContentId) return false;

    const contentItem = contentList.find((c) => c.id === this.currentContentId);
    const data = this.contentData[this.currentContentId] as Record<
      string,
      unknown
    >;

    if (!contentItem || !data) return false;

    // Get schema for this content type
    const schema = contentSchemas[contentItem.component as ContentComponent];
    if (!schema) return false;

    // Validate with Zod schema
    const result = schema.safeParse(data);
    return result.success;
  }

  /**
   * Manage auto-update timer based on contentChanged flag
   */
  private manageAutoUpdateTimer(): void {
    // Clear existing timers
    this.clearAutoUpdateTimer();

    // Start new timer only if:
    // 1. Content changed
    // 2. We have generated QR before
    // 3. Current content is valid
    if (this.contentChanged && this.hasGeneratedQr && this.isContentValid()) {
      this.startAutoUpdateTimer();
    }
  }

  /**
   * Start auto-update timer (30 seconds with countdown)
   */
  private startAutoUpdateTimer(): void {
    this.autoUpdateCountdown = 30;

    // Countdown timer (every second)
    this.autoUpdateTimerInterval = window.setInterval(() => {
      this.autoUpdateCountdown--;

      if (this.autoUpdateCountdown <= 0) {
        this.clearAutoUpdateTimer();
        // Trigger auto-update
        this.sendEvent({ type: 'AUTO_UPDATE_TRIGGER' });
      }
    }, 1000);
  }

  /**
   * Clear auto-update timer
   */
  private clearAutoUpdateTimer(): void {
    if (this.autoUpdateTimerInterval) {
      clearInterval(this.autoUpdateTimerInterval);
      this.autoUpdateTimerInterval = null;
    }
    if (this.autoUpdateTimeout) {
      clearTimeout(this.autoUpdateTimeout);
      this.autoUpdateTimeout = null;
    }
    this.autoUpdateCountdown = 0;
  }

  /**
   * Fully reset the editor for a brand-new code.
   *
   * Centralized, guaranteed clean slate: revokes/clears the rendered QR result
   * and hard-resets the state machine (settings, content, generation flags).
   * This is the single entry point for every "create new" path so stale data
   * from a previous generation can never leak into a new session.
   *
   * The machine handles `RESET` from any state (root-level handler), so this
   * is reliable regardless of where the editor was left.
   */
  @action
  resetForCreate(): void {
    this.clearQrResult();
    this.reset();
  }

  /**
   * Cleanup timers on service destruction
   */
  willDestroy(): void {
    super.willDestroy();
    this.clearAutoUpdateTimer();
  }
}

declare module '@ember/service' {
  interface Registry {
    'qr-editor': QrEditorService;
  }
}
