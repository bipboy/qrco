import { action } from '@ember/object';
import type Owner from '@ember/owner';
import Service, { service } from '@ember/service';
import { tracked } from '@glimmer/tracking';
import { createActor } from 'xstate';
import {
  type MarkerEditorContext,
  markerEditorMachine,
} from '../mashines/marker-editor';
import type { MarkerAsset } from '../types/marker-editor';
import {
  IDENTITY_TRANSFORM,
  type MarkerTransform,
  toAffineCoeffs,
} from '../utils/marker-transform';
import { classifyMarker, validateMarker } from '../utils/marker-wasm';
import {
  describeWarning,
  type QrValidationReport,
} from '../utils/qr-render-engine';
import { sanitizeSvg } from '../utils/svg-sanitize';
import type MarkerLibraryService from './marker-library';
import type QrEditorService from './qr-editor';

/** Upload guard: max SVG size mirrors the Rust `MAX_INPUT_BYTES` (256 KB). */
const MAX_SVG_BYTES = 256 * 1024;
/**
 * Max length of a marker name. Kept short on purpose: the name is a label, not
 * a description.
 */
export const MAX_MARKER_NAME_LENGTH = 124;

/**
 * Drives the custom finder-marker editor: owns the machine, classifies the
 * uploaded SVG into frame/eye geometry, and persists the result to the marker
 * library. Mirrors the QR editor's split (machine holds state, service does the
 * async work and feeds result events back).
 *
 * Scannability validation is explicit, not live: it renders a full QR with the
 * marker on all three finders and runs the detector, which is too heavy to run
 * on every slider tick. It fires only when the user clicks the check action.
 * Saving currently requires a placed marker, but does not wait for or enforce
 * a scannability result.
 */
export default class MarkerEditorService extends Service {
  @service('marker-library') declare library: MarkerLibraryService;
  @service('qr-editor') declare qrEditor: QrEditorService;

  private actor = createActor(markerEditorMachine);
  /** Guards against a stale async classify overwriting a newer one. */
  private classifyToken = 0;
  /** Same guard for the heavier, explicit validation pass. */
  private validateToken = 0;
  /**
   * Id of the saved marker being edited, or `null` for a brand-new one. Set by
   * {@link edit}; makes {@link save} overwrite the existing asset instead of
   * creating a duplicate. Cleared on a fresh upload, save, or reset.
   */
  @tracked editingId: string | null = null;

  @tracked stateValue = 'idle';
  @tracked svg: string | null = null;
  @tracked transform: MarkerTransform = { ...IDENTITY_TRANSFORM };
  @tracked name = '';
  @tracked isBusy = false;
  /** A scannability render+validate pass is in flight (separate from classify). */
  @tracked isValidating = false;
  @tracked error: string | null = null;
  @tracked placement: MarkerEditorContext['placement'] = 'empty';
  @tracked validation: MarkerEditorContext['validation'] = null;
  @tracked pattern: MarkerEditorContext['pattern'] = null;

  constructor(owner: Owner) {
    super(owner);
    this.actor.start();
    this.actor.subscribe((state) => {
      this.stateValue = String(state.value);
      this.syncFromMachine(state.context);
    });
  }

  private syncFromMachine(ctx: MarkerEditorContext): void {
    this.svg = ctx.svg;
    this.transform = ctx.transform;
    // Single choke point for the name: clamp here so the input value, the
    // saved asset and an edited legacy marker can never exceed the limit,
    // regardless of how the name entered the machine (typing, paste, load).
    this.name = ctx.name.slice(0, MAX_MARKER_NAME_LENGTH);
    this.isBusy = ctx.isBusy;
    this.error = ctx.error;
    this.placement = ctx.placement;
    this.validation = ctx.validation;
    this.pattern = ctx.pattern;
  }

  // ── Derived UI state ───────────────────────────────────────────────

  get isPlaced(): boolean {
    return this.placement === 'placed';
  }

  get isScannable(): boolean {
    return this.validation?.scannable === true;
  }

  /** Has the current geometry been run through validation at all? */
  get isValidated(): boolean {
    return this.validation !== null;
  }

  /**
   * Save is gated on placement only. The explicit scannability check remains
   * available, but its result currently does not block persistence.
   */
  get canSave(): boolean {
    return this.isPlaced;
  }

  /**
   * Human-readable scannability problems for the current report, if failing.
   *
   * Leads with a marker-specific explanation (the editor's payload is fine; the
   * issue is the finder geometry), then appends the validator's own advisories.
   * This keeps the artwork flow understandable: the user learns *why* the eye
   * does not scan and what to change, rather than seeing a bare "error".
   */
  get problems(): string[] {
    const report = this.validation;
    if (!report || report.scannable) return [];

    const out: string[] = [];
    const decoded = report.version != null;
    if (!decoded) {
      // The detector never locked onto a symbol - almost always because the
      // frame no longer reads as a solid square ring with a clear gap.
      out.push(this.qrEditor.intl.t('marker.problem.frame'));
    } else if (!report.decodedMatches) {
      out.push(this.qrEditor.intl.t('marker.problem.payload'));
    }

    for (const warning of report.warnings) {
      const message = this.qrEditor.intl.t(describeWarning(warning), {
        ...warning,
        ratio: warning.ratio?.toFixed(1) ?? '',
      });
      if (!out.includes(message)) out.push(message);
    }
    return out.length > 0
      ? out
      : [this.qrEditor.intl.t('marker.problem.unknown')];
  }

  /**
   * Compact, human-readable summary of what the detector actually measured -
   * contrast, symbol version, and the decoded payload - shown after a check so
   * the verdict is transparent rather than a bare pass/fail. `null` until the
   * current geometry has been validated.
   */
  get validationDetails(): string | null {
    const report = this.validation;
    if (!report) return null;
    const parts = [
      this.qrEditor.intl.t('marker.validation.contrast', {
        contrast: report.contrast.toFixed(1),
      }),
    ];
    if (report.version != null) {
      parts.push(
        this.qrEditor.intl.t('marker.validation.version', {
          version: report.version,
        })
      );
    }
    if (report.scannable && report.decodedText) {
      parts.push(
        this.qrEditor.intl.t('marker.validation.decoded', {
          text: report.decodedText,
        })
      );
    } else if (!report.scannable) {
      parts.push(this.qrEditor.intl.t('marker.validation.notDetected'));
    }
    return parts.join(' · ');
  }

  // ── Upload ─────────────────────────────────────────────────────────

  /**
   * Validate, sanitize, and load an uploaded SVG file, then classify it once.
   * Returns an error string on rejection.
   */
  @action
  async handleFile(file: File): Promise<string | null> {
    if (file.type !== 'image/svg+xml' && !file.name.endsWith('.svg')) {
      return this.qrEditor.intl.t('marker.upload.error.type');
    }
    if (file.size > MAX_SVG_BYTES) {
      return this.qrEditor.intl.t('marker.upload.error.size');
    }

    const raw = await file.text();
    const result = sanitizeSvg(raw);
    if (!result.ok || !result.svg) {
      return this.qrEditor.intl.t(result.error ?? 'marker.error.svgProcess');
    }

    this.actor.send({ type: 'UPLOAD_SVG', svg: result.svg });
    this.editingId = null;
    void this.reclassify();
    return null;
  }

  /**
   * Re-open a saved marker for editing: load its sanitized SVG, placement and
   * name, switch the workspace into marker mode, and classify once for the live
   * preview. Tracks the asset id so {@link save} overwrites it in place.
   */
  @action
  edit(asset: MarkerAsset): void {
    this.editingId = asset.id;
    this.actor.send({
      type: 'LOAD_ASSET',
      svg: asset.svg,
      transform: asset.transform,
      name: asset.name,
    });
    this.qrEditor.enterMarkerMode();
    void this.reclassify();
  }

  /**
   * Fork the open marker into a new, unsaved identity: keep the current
   * geometry and name but drop the link to the original,
   * so the next save/push creates a separate marker instead of overwriting the
   * source. Repeatable - each call just re-numbers the name - so the user can
   * spin off several variants (e.g. one per finder corner) in a row without
   * disturbing the original. Geometry and any scannability verdict are kept.
   */
  @action
  duplicate(): void {
    if (!this.svg) return;
    this.editingId = null;
    this.setName(this.copyName(this.name));
  }

  /**
   * Next name for a duplicated marker: appends a localized copy suffix, then
   * increments its number on every further duplicate.
   */
  private copyName(name: string): string {
    const trimmed = name.trim();
    const suffix = this.qrEditor.intl.t('marker.copy');
    const match = trimmed.match(/^(.*?)\s*\((.+?)(?:\s+(\d+))?\)$/);
    if (match?.[2] === suffix) {
      const base =
        match[1]?.trim() || this.qrEditor.intl.t('marker.defaultName');
      const current = match[3] ? Number.parseInt(match[3], 10) : 1;
      return `${base} (${suffix} ${current + 1})`;
    }
    return `${trimmed || this.qrEditor.intl.t('marker.defaultName')} (${suffix})`;
  }

  // ── Transform & name ───────────────────────────────────────────────

  @action
  setTransform(transform: MarkerTransform): void {
    this.actor.send({ type: 'UPDATE_TRANSFORM', transform });
    void this.reclassify();
  }

  @action
  setName(name: string): void {
    // Clamp here too: paste, IME and programmatic callers can bypass the
    // input's native maxlength.
    this.actor.send({
      type: 'SET_NAME',
      name: name.slice(0, MAX_MARKER_NAME_LENGTH),
    });
  }

  // ── Classification ─────────────────────────────────────────────────

  /**
   * Classify the current SVG + transform into frame/eye geometry and feed the
   * result back to the machine (drives the preview and "placed" state). Token
   * guard ensures a slow call cannot clobber a newer one. Re-classifying clears
   * any prior scannability report (handled in the machine), so the user can
   * re-check after an edit. Validation itself is explicit - see `validate`.
   */
  private async reclassify(): Promise<void> {
    const svg = this.svg;
    if (!svg) return;
    const token = ++this.classifyToken;

    try {
      const pattern = await classifyMarker(svg, toAffineCoeffs(this.transform));
      if (token !== this.classifyToken) return;
      this.actor.send({ type: 'MARKER_CLASSIFIED', pattern });
    } catch (e) {
      if (token !== this.classifyToken) return;
      this.actor.send({
        type: 'MARKER_FAILED',
        error: e instanceof Error ? e.message : 'marker.error.classify',
      });
    }
  }

  // ── Validation ─────────────────────────────────────────────────────

  /**
   * Explicit check: render a QR with the current marker on all three
   * finders and run the detector, storing the report. Heavy (full GPU render),
   * so it never runs on its own - only when the user explicitly checks.
   * Returns the report, or `null` if the pass errored or was superseded.
   */
  @action
  async validate(): Promise<QrValidationReport | null> {
    const pattern = this.pattern;
    if (!pattern || !this.isPlaced) return null;
    const token = ++this.validateToken;
    this.isValidating = true;

    try {
      const report = await validateMarker(pattern);
      if (token !== this.validateToken) return null;
      this.actor.send({ type: 'MARKER_VALIDATED', report });
      return report;
    } catch (e) {
      if (token !== this.validateToken) return null;
      this.actor.send({
        type: 'MARKER_FAILED',
        error: e instanceof Error ? e.message : 'marker.error.validate',
      });
      return null;
    } finally {
      // Only the latest pass owns the flag; a superseding pass keeps it set.
      if (token === this.validateToken) this.isValidating = false;
    }
  }

  // ── Persistence ────────────────────────────────────────────────────

  /**
   * Build a `MarkerAsset` from the current editor state under the given id, or
   * `null` when there is nothing to persist (no svg/pattern yet).
   */
  private buildAsset(id: string): MarkerAsset | null {
    if (!this.svg || !this.pattern) return null;
    return {
      id,
      name:
        this.name.trim().slice(0, MAX_MARKER_NAME_LENGTH) ||
        this.qrEditor.intl.t('marker.defaultName'),
      svg: this.svg,
      transform: this.transform,
      pattern: this.pattern,
      createdAt: Date.now(),
    };
  }

  /**
   * Persist a placed marker without requiring a scannability check.
   * Returns `false` when there is no classified marker or the machine rejects
   * the save transition.
   */
  @action
  async save(): Promise<boolean> {
    if (!this.canSave || !this.svg || !this.pattern) return false;

    const id = this.editingId ?? crypto.randomUUID();
    const asset = this.buildAsset(id);
    if (!asset) return false;

    // The machine guard re-checks placement on the SAVE transition.
    this.actor.send({ type: 'SAVE' });
    if (this.stateValue !== 'saving') return false;

    try {
      await this.library.save(asset);
    } catch (e) {
      this.actor.send({
        type: 'MARKER_FAILED',
        error: e instanceof Error ? e.message : 'marker.error.save',
      });
      return false;
    }

    this.actor.send({ type: 'SAVED', asset });
    this.editingId = null;
    this.qrEditor.exitMarkerMode();
    return true;
  }

  @action
  reset(): void {
    // Invalidate any in-flight classify/validate so a late result cannot
    // repopulate state after the reset.
    this.classifyToken++;
    this.validateToken++;
    this.isValidating = false;
    this.editingId = null;
    this.actor.send({ type: 'RESET' });
  }

  @action
  cancel(): void {
    this.qrEditor.exitMarkerMode();
  }
}

declare module '@ember/service' {
  interface Registry {
    'marker-editor': MarkerEditorService;
  }
}
