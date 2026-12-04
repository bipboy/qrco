import {
  BstBanner,
  BstIconAlert,
  BstIconCheck,
  BstSpinner,
} from '@bipboys/basestrom';
import { MonoParagraphXSmall } from '@bipboys/basestrom/components/typography/index';
import { action } from '@ember/object';
import type Owner from '@ember/owner';
import { service } from '@ember/service';
import { t } from 'ember-intl';
import type { IntlService } from 'ember-intl';
import Component from '@glimmer/component';
import { tracked } from '@glimmer/tracking';
import EmptyState from 'showcase/components/ui/empty-state/index.gts';
import type QrEditorService from 'showcase/services/qr-editor';
import type { ContentData, QrCodeInfo } from 'showcase/types/qr-editor';
import { contentList } from 'showcase/types/qr-editor';
import { formatContentText } from 'showcase/utils/content-to-text';
import {
  describeWarning,
  type QrValidationReport,
  renderToBlob,
  validateRender,
} from 'showcase/utils/qr-render-engine';
import './display.css';
import { o } from './display.stylex';
import CanvasPlaceholder from './placeholder.gts';

export interface QrDisplaySignature {
  Args: {
    data?: () => ContentData | null;
    qrDataUrl: string | null;
    qrInfo: QrCodeInfo | null;
    lastGeneratedBlob: Blob | null;
    onStateChange: (state: {
      qrDataUrl: string | null;
      qrInfo: QrCodeInfo | null;
      lastGeneratedBlob: Blob | null;
    }) => void;
  };
}

export default class QrDisplay extends Component<QrDisplaySignature> {
  @service declare intl: IntlService;
  @service('qr-editor') declare qrEditor: QrEditorService;

  o = o;

  /**
   * Use machine state for generating and error states
   */
  get isGenerating(): boolean {
    return this.qrEditor.isGenerating;
  }

  get error(): string | null {
    return this.qrEditor.error;
  }

  get errorTitle(): string {
    const err = this.error ?? '';
    if (err.includes('qr.error.noData'))
      return this.intl.t('qr.error.noData.title');
    if (err.includes('DataOverCapacity') || err.includes('too long'))
      return this.intl.t('qr.error.tooMuchData.title');
    return this.intl.t('qr.error.generation.title');
  }

  get errorMessage(): string {
    const err = this.error ?? '';
    if (err.startsWith('validation.')) return this.intl.t(err);
    if (err.includes('qr.error.noData')) {
      return this.intl.t('qr.error.noData.message');
    }
    if (err.includes('DataOverCapacity') || err.includes('too long')) {
      return this.intl.t('qr.error.tooMuchData.message');
    }
    return err;
  }

  private previousIsGenerating = false;
  private unsubscribeFromMachine?: () => void;

  /** Detector-backed scannability report for the current render (background). */
  @tracked validation: QrValidationReport | null = null;

  get scannable(): boolean | null {
    return this.validation ? this.validation.scannable : null;
  }

  get validationWarnings(): string[] {
    return (
      this.validation?.warnings.map((warning) =>
        this.intl.t(describeWarning(warning), {
          ...warning,
          ratio: warning.ratio?.toFixed(1) ?? '',
        })
      ) ?? []
    );
  }

  get scannabilityLabel(): string {
    if (!this.validation) return '';
    return this.intl.t(
      this.validation.scannable
        ? 'qr.scannability.readable'
        : 'qr.scannability.unreadable'
    );
  }

  get scanTitle(): string {
    return this.intl.t('qr.scannability.title', {
      status: this.scannabilityLabel,
    });
  }

  get scanMessage(): string | undefined {
    if (!this.validationWarnings.length) return undefined;
    return this.validationWarnings.join('; ');
  }

  constructor(owner: Owner, args: QrDisplaySignature['Args']) {
    super(owner, args);

    // Subscribe to machine state to trigger generation when isGenerating becomes true
    this.unsubscribeFromMachine = this.qrEditor.subscribeToMachineState(
      (context) => {
        if (context.isGenerating && !this.previousIsGenerating) {
          this.previousIsGenerating = true;
          this.performGenerate();
        } else if (!context.isGenerating) {
          this.previousIsGenerating = false;
        }
      }
    );
  }

  willDestroy(): void {
    super.willDestroy();
    this.unsubscribeFromMachine?.();
  }

  get contentText(): string {
    const data = this.args.data?.();
    if (!data) return '';

    const contentId = this.qrEditor.currentContentId;
    if (!contentId) return '';

    const contentItem = contentList.find((c) => c.id === contentId);
    if (!contentItem) return '';

    return formatContentText(
      contentItem.component,
      data as unknown as Record<string, unknown>
    );
  }

  // ── Actions ─────────────────────────────────────────────────────

  @action
  async performGenerate(): Promise<void> {
    // Clear any stale scannability verdict for the previous render.
    this.validation = null;
    try {
      const wasm = await this.qrEditor.loadWasm();
      const text = this.contentText;
      const settings = this.qrEditor.settings;
      const result = await renderToBlob({
        wasm,
        settings,
        text,
        formatId: settings.render.format,
      });

      if (this.args.qrDataUrl) {
        URL.revokeObjectURL(this.args.qrDataUrl);
      }
      const newQrDataUrl = URL.createObjectURL(result.blob);

      this.args.onStateChange({
        qrDataUrl: newQrDataUrl,
        qrInfo: result.qrInfo,
        lastGeneratedBlob: result.blob,
      });

      this.qrEditor.completeQrGeneration();

      // Validate in the background so the verdict never delays the preview.
      this.runValidation(wasm, settings, text);
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'Unknown error';
      this.args.onStateChange({
        qrDataUrl: this.args.qrDataUrl,
        qrInfo: this.args.qrInfo,
        lastGeneratedBlob: this.args.lastGeneratedBlob,
      });
      this.qrEditor.failQrGeneration(errorMessage);
    }
  }

  /**
   * Render the symbol again to pixels and run the detector-backed validator.
   * Fire-and-forget: failures simply leave the verdict cleared.
   */
  private async runValidation(
    wasm: Awaited<ReturnType<QrEditorService['loadWasm']>>,
    settings: QrEditorService['settings'],
    text: string
  ): Promise<void> {
    try {
      this.validation = await validateRender({ wasm, settings, text });
    } catch {
      this.validation = null;
    }
  }

  <template>
    <div class="qr-display">
      {{#if this.error}}
        <div class="qr-display__canvas-wrap">
          <div class="qr-display__canvas">
            <div class="qr-display__error">
              <EmptyState
                @title={{this.errorTitle}}
                @message={{this.errorMessage}}
                @iconSize="48px"
              />
            </div>
          </div>
        </div>
      {{else}}
        <div class="qr-display__canvas-wrap">
          <div class="qr-display__canvas">
            <img
              src="/a3a41046-fd09-41f6-ab7f-d1c935a7299e.png"
              alt="placeholder"
              class="qr-display__placeholder-img"
            />
            {{#if this.isGenerating}}
              <div class="qr-display__loading">
                <BstSpinner @size="medium" aria-label={{t "qr.generate"}} />
              </div>
            {{else if @qrDataUrl}}
              <img
                src={{@qrDataUrl}}
                alt="Generated QR Code"
                class="qr-display__qr-image"
              />
            {{else}}
              <div class="qr-display__placeholder">
                <CanvasPlaceholder @showRed={{true}} />
              </div>
            {{/if}}
          </div>
        </div>
        {{#if @qrInfo}}
          <div class="qr-display__info">
            <MonoParagraphXSmall>
              {{t "qr.info.version"}}
              {{@qrInfo.version}}
              |
              {{t "qr.info.size"}}
              {{@qrInfo.size}}x{{@qrInfo.size}}
              |
              {{t "qr.info.ecc"}}
              {{@qrInfo.ecc}}
              |
              {{t "qr.info.mask"}}
              {{@qrInfo.mask}}
              |
              {{t "qr.info.fileSize"}}
              {{@qrInfo.fileSize}}
              {{t "qr.info.bytes"}}
            </MonoParagraphXSmall>
          </div>
        {{/if}}
        {{#if this.validation}}
          <BstBanner
            @overrides={{this.o.banner}}
            @kind={{if this.scannable "positive" "negative"}}
            @title={{this.scanTitle}}
            @message={{this.scanMessage}}
          >
            <:artwork>
              {{#if this.scannable}}
                <BstIconCheck @size="24px" />
              {{else}}
                <BstIconAlert @size="24px" />
              {{/if}}
            </:artwork>
          </BstBanner>
        {{/if}}
      {{/if}}
    </div>
  </template>
}
