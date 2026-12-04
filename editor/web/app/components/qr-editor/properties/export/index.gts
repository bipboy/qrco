import { BstBanner, BstButton } from '@bipboys/basestrom';
import { fn } from '@ember/helper';
import { on } from '@ember/modifier';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import { not, or } from 'ember-truth-helpers';
import type QrEditorService from 'showcase/services/qr-editor';
import {
  DOWNLOAD_FORMATS,
  renderToBlob,
  renderToPixels,
} from 'showcase/utils/qr-render-engine';
import { getQrEncodeWorker } from 'showcase/utils/qr-render-worker-manager';
import type { QrWasmModule } from 'showcase/utils/qr-wasm';
import { cn } from './index.stylex';

/** Format IDs that block the main thread during encoding (encoded in Worker). */
const HEAVY_FORMAT_IDS = new Set([2, 3, 4]); // WebP, AVIF, TIFF

export interface QrExportPanelSignature {
  Args: object;
  Element: HTMLDivElement;
}

export default class QrExportPanel extends Component<QrExportPanelSignature> {
  @service('qr-editor') declare qrEditor: QrEditorService;

  cn = cn;

  readonly downloadFormats = DOWNLOAD_FORMATS;

  @tracked downloadError: string | null = null;
  @tracked downloadingFormatId: number | null = null;

  get isGenerating(): boolean {
    return this.qrEditor.isGenerating;
  }

  /** Whether there is a renderable source (gates the buttons). */
  get hasSource(): boolean {
    return Boolean(this.qrEditor.qrDataUrl);
  }

  get isDownloading(): boolean {
    return this.downloadingFormatId !== null;
  }

  isFormatLoading = (formatId: number): boolean => {
    return this.downloadingFormatId === formatId;
  };

  @action clearDownloadError(): void {
    this.downloadError = null;
  }

  @action
  async downloadFormat(format: number): Promise<void> {
    this.downloadError = null;
    this.downloadingFormatId = format;

    try {
      const wasm = await this.qrEditor.loadWasm();
      const settings = this.qrEditor.settings;
      const text = this.qrEditor.currentContentText;

      // Editor-only optimization: reuse the last generated blob if the
      // requested format matches the one already rendered for the preview.
      if (
        format === this.qrEditor.settings.render.format &&
        this.qrEditor.lastGeneratedBlob
      ) {
        const formatOption = DOWNLOAD_FORMATS.find((f) => f.id === format);
        if (formatOption) {
          this.triggerDownload(
            this.qrEditor.lastGeneratedBlob,
            formatOption.extension
          );
          return;
        }
      }

      // Heavy formats: GPU render on main thread → encode in Worker.
      if (HEAVY_FORMAT_IDS.has(format)) {
        await this.downloadOffThread({
          wasm,
          settings,
          text,
          format,
        });
      } else {
        const result = await renderToBlob({
          wasm,
          settings,
          text,
          formatId: format,
        });
        this.triggerDownload(result.blob, result.format.extension);
      }
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'Unknown error';
      this.downloadError = this.qrEditor.intl.t('export.error', {
        message: errorMessage,
      });
    } finally {
      this.downloadingFormatId = null;
    }
  }

  private async downloadOffThread(opts: {
    wasm: QrWasmModule;
    settings: QrEditorService['settings'];
    text: string;
    format: number;
  }): Promise<void> {
    const { wasm, settings, text, format } = opts;
    try {
      const { pixels, width, height } = await renderToPixels({
        wasm,
        settings,
        text,
      });
      const worker = getQrEncodeWorker();
      const result = await worker.encode(pixels, width, height, format);
      this.triggerDownload(result.blob, result.extension);
    } catch (err) {
      console.warn('Worker encoding failed, falling back:', err);
      const result = await renderToBlob({
        wasm,
        settings,
        text,
        formatId: format,
      });
      this.triggerDownload(result.blob, result.format.extension);
    }
  }

  private triggerDownload(blob: Blob, extension: string): void {
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `qrcode.${extension}`;
    a.click();
    URL.revokeObjectURL(url);
  }

  <template>
    <div class={{this.cn.root}} ...attributes>
      {{#if this.downloadError}}
        <BstBanner
          @kind="warning"
          @message={{this.downloadError}}
          @actionLabel={{t "common.hide"}}
          @onActionClick={{this.clearDownloadError}}
        />
      {{/if}}
      <div class={{this.cn.section}}>
        <div class={{this.cn.formats}}>
          {{#each this.downloadFormats as |format|}}
            <BstButton
              @kind="secondary"
              @size="small"
              @isLoading={{this.isFormatLoading format.id}}
              @disabled={{or
                this.isGenerating
                this.isDownloading
                (not this.hasSource)
              }}
              {{on "click" (fn this.downloadFormat format.id)}}
            >
              {{format.label}}
            </BstButton>
          {{/each}}
        </div>
      </div>
    </div>
  </template>
}

declare module '@glint/ember-tsc/types' {
  export default interface Registry {
    QrExportPanel: typeof QrExportPanel;
  }
}
