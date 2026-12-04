import {
  BstBanner,
  BstButton,
  BstIconTrashCanFilled,
  BstLabelSmall,
  BstParagraphXSmall,
  BstSlider,
} from '@bipboys/basestrom';
import { on } from '@ember/modifier/on';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { tracked } from '@glimmer/tracking';
import { t } from 'ember-intl';
import truncateHelper from 'showcase/helpers/_truncate';
import type QrEditorService from 'showcase/services/qr-editor';
import { IconUpload } from './icons.gts';
import { cn, o } from './index.stylex';

export interface LogoUploadSignature {
  Args: {
    onUploadStart?: () => void;
    onUploadSuccess?: () => void;
    onUploadError?: (error: string) => void;
  };
}

export default class LogoUpload extends Component<LogoUploadSignature> {
  @service('qr-editor') declare qrEditor: QrEditorService;

  cn = cn;
  o = o;

  @tracked uploadError: string | null = null;
  @tracked imagePreviewUrl: string | null = null;

  // ── Validation helpers ────────────────────────────────────────────

  /**
   * Validate image file signature (magic bytes)
   * PNG: 89 50 4E 47
   * JPEG: FF D8 FF
   * WebP: RIFF ... WEBP
   */
  private async validateImageSignature(file: File): Promise<boolean> {
    const buffer = await file.slice(0, 12).arrayBuffer();
    const view = new Uint8Array(buffer);

    // PNG
    if (
      view[0] === 0x89 &&
      view[1] === 0x50 &&
      view[2] === 0x4e &&
      view[3] === 0x47
    ) {
      return true;
    }

    // JPEG
    if (view[0] === 0xff && view[1] === 0xd8 && view[2] === 0xff) {
      return true;
    }

    // WebP (RIFF ... WEBP)
    if (
      view[0] === 0x52 &&
      view[1] === 0x49 &&
      view[2] === 0x46 &&
      view[3] === 0x46 &&
      view[8] === 0x57 &&
      view[9] === 0x45 &&
      view[10] === 0x42 &&
      view[11] === 0x50
    ) {
      return true;
    }

    return false;
  }

  private async getImageDimensions(
    file: File
  ): Promise<{ width: number; height: number } | null> {
    return new Promise((resolve) => {
      const reader = new FileReader();
      reader.onload = (e) => {
        const img = new Image();
        img.onload = () => resolve({ width: img.width, height: img.height });
        img.onerror = () => resolve(null);
        img.src = e.target?.result as string;
      };
      reader.onerror = () => resolve(null);
      reader.readAsDataURL(file);
    });
  }

  private formatFileSize(bytes: number): string {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return Math.round((bytes / Math.pow(k, i)) * 100) / 100 + ' ' + sizes[i];
  }

  // ── Slider state ──────────────────────────────────────────────────

  get borderWidthValue(): number[] {
    return [this.qrEditor.settings.centerImage.borderWidth];
  }

  get sizePercentValue(): number[] {
    return [this.qrEditor.settings.centerImage.sizePercent];
  }

  @action updateBorderWidth({ value }: { value: number[] }): void {
    const borderWidth = value[0];
    if (borderWidth !== undefined) {
      this.qrEditor.updateCenterImage({ borderWidth });
    }
  }

  @action updateSizePercent({ value }: { value: number[] }): void {
    const sizePercent = value[0];
    if (sizePercent !== undefined) {
      this.qrEditor.updateCenterImage({ sizePercent });
    }
  }

  // ── Image actions ─────────────────────────────────────────────────

  @action
  private handleRemoveImage(): void {
    this.qrEditor.updateCenterImage({ image: null });
    this.imagePreviewUrl = null;
  }

  @action
  private clearUploadError(): void {
    this.uploadError = null;
  }

  willDestroy(): void {
    super.willDestroy();
    this.imagePreviewUrl = null;
  }

  @action
  private handleUploadClick(): void {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = 'image/png,image/jpeg,image/webp';

    input.onchange = async (event: Event) => {
      const target = event.target as HTMLInputElement;
      const file = target.files?.[0];
      if (!file) return;

      this.uploadError = null;
      this.args.onUploadStart?.();

      if (file.size > 1024 * 1024) {
        const error = this.qrEditor.intl.t('logo.upload.error.size');
        this.uploadError = error;
        this.args.onUploadError?.(error);
        return;
      }

      const validTypes = ['image/png', 'image/jpeg', 'image/webp'];
      if (!validTypes.includes(file.type)) {
        const error = this.qrEditor.intl.t('logo.upload.error.type');
        this.uploadError = error;
        this.args.onUploadError?.(error);
        return;
      }

      const isValidSignature = await this.validateImageSignature(file);
      if (!isValidSignature) {
        const error = this.qrEditor.intl.t('logo.upload.error.invalid');
        this.uploadError = error;
        this.args.onUploadError?.(error);
        return;
      }

      const dimensions = await this.getImageDimensions(file);
      if (!dimensions) {
        const error = this.qrEditor.intl.t('logo.upload.error.dimensions');
        this.uploadError = error;
        this.args.onUploadError?.(error);
        return;
      }

      if (dimensions.width > 2048 || dimensions.height > 2048) {
        const error = this.qrEditor.intl.t('logo.upload.error.resolution', {
          width: dimensions.width,
          height: dimensions.height,
        });
        this.uploadError = error;
        this.args.onUploadError?.(error);
        return;
      }

      this.qrEditor.updateCenterImage({
        image: { blob: file, name: file.name, size: file.size },
      });

      const reader = new FileReader();
      reader.onload = (e) => {
        this.imagePreviewUrl = e.target?.result as string;
      };
      reader.readAsDataURL(file);

      this.args.onUploadSuccess?.();
    };

    input.click();
  }

  <template>
    <div class={{this.cn.root}}>
      {{#if this.uploadError}}
        <BstBanner
          @kind="negative"
          @message={{this.uploadError}}
          @actionLabel={{t "common.hide"}}
          @onActionClick={{this.clearUploadError}}
        />
      {{/if}}

      <div class={{this.cn.row}}>
        <div class={{this.cn.actions}}>
          <BstButton
            @kind="secondary"
            @size="small"
            {{on "click" this.handleUploadClick}}
          >
            <:startEnhancer>
              <IconUpload @size="14px" />
            </:startEnhancer>
            <:default>{{t "common.add"}}</:default>
          </BstButton>

          <div class={{this.cn.fileInfo}}>
            {{#if this.qrEditor.settings.centerImage.image}}
              {{#if this.imagePreviewUrl}}
                <img
                  src={{this.imagePreviewUrl}}
                  alt={{t "logo.preview.alt"}}
                  class={{this.cn.preview}}
                />
              {{/if}}
              <div class={{this.cn.fileMeta}}>
                <BstParagraphXSmall @overrides={{this.o.paragraphReset}}>
                  {{t "logo.file"}}
                  <strong>{{truncateHelper
                      this.qrEditor.settings.centerImage.image.name
                      width=12
                    }}</strong>
                </BstParagraphXSmall>
                <BstParagraphXSmall @overrides={{this.o.paragraphReset}}>
                  {{t "logo.size"}}
                  <strong>{{this.formatFileSize
                      this.qrEditor.settings.centerImage.image.size
                    }}</strong>
                </BstParagraphXSmall>
              </div>
            {{else}}
              <BstParagraphXSmall @overrides={{this.o.paragraphReset}}>
                {{t "logo.upload.hint"}},
                <br />
                {{t "logo.upload.formats"}}
              </BstParagraphXSmall>
            {{/if}}
          </div>
        </div>

        {{#if this.qrEditor.settings.centerImage.image}}
          <div>
            <BstButton
              @kind="dangerSecondary"
              @size="small"
              @shape="square"
              aria-label={{t "logo.remove"}}
              {{on "click" this.handleRemoveImage}}
            >
              <BstIconTrashCanFilled @size="16px" />
            </BstButton>
          </div>

        {{/if}}
      </div>

      {{! Border width range }}
      {{#if this.qrEditor.settings.centerImage.image}}
        <div class={{this.cn.sliderSection}}>
          <div class={{this.cn.sliderHeader}}>
            <BstLabelSmall>{{t "logo.border"}}</BstLabelSmall>
            <BstLabelSmall>
              {{this.qrEditor.settings.centerImage.borderWidth}}px
            </BstLabelSmall>
          </div>
          <BstSlider
            @value={{this.borderWidthValue}}
            @onChange={{this.updateBorderWidth}}
            @min={{0}}
            @max={{16}}
            @step={{4}}
            @marks={{true}}
            @persistentThumb={{false}}
            @overrides={{this.o.slider}}
          />
        </div>

        <div class={{this.cn.sliderSectionSize}}>
          <div class={{this.cn.sliderHeader}}>
            <BstLabelSmall>{{t "logo.scale"}}</BstLabelSmall>
            <BstLabelSmall>
              {{this.qrEditor.settings.centerImage.sizePercent}}%
            </BstLabelSmall>
          </div>
          <BstSlider
            @value={{this.sizePercentValue}}
            @onChange={{this.updateSizePercent}}
            @min={{20}}
            @max={{30}}
            @step={{1}}
            @marks={{true}}
            @persistentThumb={{false}}
            @overrides={{this.o.slider}}
          />
        </div>
      {{/if}}
    </div>
  </template>
}
