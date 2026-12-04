import { BstDivider, BstLabelLarge, BstSlider } from '@bipboys/basestrom';
import {
  MonoLabelSmall,
  ParagraphXSmall,
} from '@bipboys/basestrom/components/typography/index';
import { action } from '@ember/object';
import { service } from '@ember/service';
import { htmlSafe } from '@ember/template';
import Component from '@glimmer/component';
import { t } from 'ember-intl';
import type QrEditorService from 'showcase/services/qr-editor';
import QrEditorDesign from './design/index';
import { cn, o } from './index.stylex';
import RandomButton from './random-button.gts';
import QrSettings from './settings/index.gts';

/**
 * `rangeOffset` was used to patch the shadow DOM of the legacy `<md-slider>`
 * component. The settings/logo-upload panels now use `<BstSlider>` which is a
 * plain Glimmer component - no shadow DOM, no patch needed. We keep an empty
 * stub so existing `{{didInsert rangeOffset}}` callsites stay compatible
 * during the migration; they can be removed when those references are cleaned
 * up.
 */
export const rangeOffset = (): void => {
  /* no-op */
};

export interface QrEditorPropertiesSignature {
  Args: {
    contentData?: unknown;
    showSettings?: boolean;
    inDrawer?: boolean;
  };
}

export default class QrEditorProperties extends Component<QrEditorPropertiesSignature> {
  @service('qr-editor') declare qrEditor: QrEditorService;

  cn = cn;
  o = o;

  get resolution(): number {
    return this.qrEditor.settings.render.size;
  }

  get resolutionDisplay(): string {
    const size = this.resolution;
    return `${size} x ${size}`;
  }

  get resolutionSliderValue(): number[] {
    return [this.resolution];
  }

  @action
  updateResolution({ value }: { value: number[] }): void {
    const size = value[0];
    if (size !== undefined) {
      this.qrEditor.updateRender({ size });
    }
  }

  get cardClassName(): string | undefined {
    return this.args.inDrawer ? this.cn.cardDrawer : this.cn.card;
  }

  private handleRandomClick = () => {
    void this.qrEditor.generateRandomDesign();
  };

  <template>
    <div class={{this.cn.root}}>
      <div class={{this.cn.display}}>
        <div class={{this.cardClassName}}>
          {{#if @showSettings}}
            <QrSettings @data={{@contentData}} />
          {{else}}
            <div class={{this.cn.cardSection}}>
              <div class={{this.cn.cardSectionLabelWrapper}}>
                <div class={{this.cn.cardSectionLabel}}>
                  <BstLabelLarge @overrides={{this.o.heading}}>
                    {{t "properties.resolution"}}
                  </BstLabelLarge>
                  <MonoLabelSmall
                    style={{htmlSafe "margin-top:4px"}}
                    @overrides={{this.o.heading}}
                  >
                    {{this.resolutionDisplay}}
                  </MonoLabelSmall>
                </div>
                <ParagraphXSmall @overrides={{this.o.subHeading}}>
                  {{t "properties.pixels"}}
                </ParagraphXSmall>
              </div>
              <BstSlider
                @value={{this.resolutionSliderValue}}
                @onChange={{this.updateResolution}}
                @min={{256}}
                @max={{2048}}
                @step={{256}}
                @marks={{true}}
                @persistentThumb={{false}}
                @overrides={{this.o.slider}}
              />
            </div>

            <BstDivider
              style={{htmlSafe "margin-top: 10px; margin-bottom: 24px;"}}
              @size="section"
            />

            <div class={{this.cn.cardSection}}>
              <div class={{this.cn.cardSectionHead}}>
                <BstLabelLarge @overrides={{this.o.heading}}>
                  {{t "properties.design"}}
                </BstLabelLarge>
                <RandomButton @onClick={{this.handleRandomClick}} />
              </div>
              <QrEditorDesign />
            </div>
          {{/if}}
        </div>
      </div>
    </div>
  </template>
}
