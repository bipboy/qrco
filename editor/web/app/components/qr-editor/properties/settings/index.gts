import {
  BstBanner,
  BstButton,
  BstCheckbox,
  BstDivider,
  BstLabelMedium,
  BstLabelSmall,
  BstParagraphXSmall,
  BstSlider,
} from '@bipboys/basestrom';
import { on } from '@ember/modifier';
import { action } from '@ember/object';
import type Owner from '@ember/owner';
import didInsert from '@ember/render-modifiers/modifiers/did-insert';
import { service } from '@ember/service';
import { htmlSafe } from '@ember/template';
import Component from '@glimmer/component';
import { tracked } from '@glimmer/tracking';
import { t } from 'ember-intl';
import type QrEditorService from '../../../../services/qr-editor';
import { rangeOffset } from '../index';
import { cn, o } from './index.stylex';

export interface QrSettingsSignature {
  Args: {
    data?: unknown;
  };
}

export default class QrSettings extends Component<QrSettingsSignature> {
  @service('qr-editor') declare qrEditor: QrEditorService;

  cn = cn;
  o = o;

  @tracked lastMaskValue = 0;

  private unsubscribeFromMachine?: () => void;

  constructor(owner: Owner, args: QrSettingsSignature['Args']) {
    super(owner, args);
    this.lastMaskValue = this.qrEditor.settings.generation.mask ?? 0;

    this.unsubscribeFromMachine = this.qrEditor.subscribeToMachineState(
      (context) => {
        if (
          !context.hasGeneratedQr &&
          context.settings.generation.mask === null
        ) {
          this.lastMaskValue = 0;
        }
      }
    );
  }

  willDestroy(): void {
    super.willDestroy();
    this.unsubscribeFromMachine?.();
  }

  get isMaskAuto(): boolean {
    return this.qrEditor.settings.generation.mask === null;
  }

  get maskSliderValue(): number[] {
    const currentMask = this.qrEditor.settings.generation.mask;
    return [currentMask === null ? this.lastMaskValue : currentMask];
  }

  get eccSliderValue(): number[] {
    return [this.qrEditor.settings.generation.ecc];
  }

  get versionSliderValue(): number[] {
    const { minVersion, maxVersion } = this.qrEditor.settings.generation;
    return [minVersion, maxVersion];
  }

  get versionLabel(): string {
    const { minVersion, maxVersion } = this.qrEditor.settings.generation;
    return this.qrEditor.intl.t('settings.version.label', {
      min: minVersion,
      max: maxVersion,
    });
  }

  eccToLabel = (v: number): string => {
    return ['7%', '15%', '25%', '30%'][v] ?? String(v);
  };

  @action updateEcc({ value }: { value: number[] }): void {
    const ecc = value[0];
    if (ecc !== undefined) {
      this.qrEditor.updateGeneration({ ecc });
    }
  }

  @action updateMask({ value }: { value: number[] }): void {
    const mask = value[0];
    if (mask !== undefined) {
      this.lastMaskValue = mask;
      this.qrEditor.updateGeneration({ mask });
    }
  }

  @action toggleMaskAuto(event: Event): void {
    const checkbox = event.target as HTMLInputElement;
    if (checkbox.checked) {
      const currentMask = this.qrEditor.settings.generation.mask;
      if (currentMask !== null) {
        this.lastMaskValue = currentMask;
      }
      this.qrEditor.updateGeneration({ mask: null });
    } else {
      this.qrEditor.updateGeneration({ mask: this.lastMaskValue });
    }
  }

  @action updateBoostEcc(event: Event): void {
    const checkbox = event.target as HTMLInputElement;
    this.qrEditor.updateGeneration({ boostEcc: checkbox.checked });
  }

  @action updateVersion({ value }: { value: number[] }): void {
    const [minVersion, maxVersion] = value;
    if (minVersion !== undefined && maxVersion !== undefined) {
      this.qrEditor.updateGeneration({ minVersion, maxVersion });
    }
  }

  @action resetSettings(): void {
    this.qrEditor.reset();
  }

  <template>
    <div class={{this.cn.root}} {{didInsert rangeOffset}}>
      <BstBanner
        @kind="warning"
        @title={{t "settings.banner.title"}}
        @message={{t "settings.banner.message"}}
        @overrides={{this.o.banner}}
      />
      {{! ── ECC ─────────────────────────────────────────────────────── }}
      <div class={{this.cn.section}}>
        <div class={{this.cn.sectionHeader}}>
          <BstLabelMedium @overrides={{this.o.heading}}>
            {{t "settings.ecc.title"}}
          </BstLabelMedium>
          <BstParagraphXSmall @overrides={{this.o.hint}}>
            {{t "settings.ecc.description"}}
          </BstParagraphXSmall>
        </div>
        <BstSlider
          @value={{this.eccSliderValue}}
          @onChange={{this.updateEcc}}
          @min={{0}}
          @max={{3}}
          @step={{1}}
          @marks={{true}}
          @persistentThumb={{false}}
          @valueToLabel={{this.eccToLabel}}
        />
        <div class={{this.cn.toggleSection}}>
          <BstParagraphXSmall @overrides={{this.o.hint}}>
            {{t "settings.ecc.boostDescription"}}
          </BstParagraphXSmall>
          <BstCheckbox
            @checked={{this.qrEditor.settings.generation.boostEcc}}
            @onChange={{this.updateBoostEcc}}
          >
            <BstLabelSmall>{{t "settings.ecc.boost"}}</BstLabelSmall>
          </BstCheckbox>
        </div>
      </div>

      <BstDivider class={{this.cn.spacer}} />

      {{! ── Mask ────────────────────────────────────────────────────── }}
      <div class={{this.cn.section}}>
        <div class={{this.cn.sectionHeader}}>
          <BstLabelMedium @overrides={{this.o.heading}}>
            {{t "settings.mask.title"}}
          </BstLabelMedium>
          <BstParagraphXSmall @overrides={{this.o.hint}}>
            {{t "settings.mask.description"}}
          </BstParagraphXSmall>
        </div>
        <div class={{this.cn.toggleSection}}>
          <BstSlider
            @value={{this.maskSliderValue}}
            @onChange={{this.updateMask}}
            @min={{0}}
            @max={{7}}
            @step={{1}}
            @marks={{true}}
            @persistentThumb={{false}}
            @disabled={{this.isMaskAuto}}
          />
          <BstParagraphXSmall @overrides={{this.o.hint}}>
            {{t "settings.mask.autoDescription"}}
          </BstParagraphXSmall>
          <BstCheckbox
            @checked={{this.isMaskAuto}}
            @onChange={{this.toggleMaskAuto}}
          >
            <BstLabelSmall>{{t "settings.auto"}}</BstLabelSmall>
          </BstCheckbox>
        </div>
      </div>

      <BstDivider class={{this.cn.spacer}} />

      {{! ── Version ─────────────────────────────────────────────────── }}
      <div class={{this.cn.section}}>
        <div class={{this.cn.sectionHeader}}>
          <BstLabelMedium @overrides={{this.o.heading}}>
            {{this.versionLabel}}
          </BstLabelMedium>
          <BstParagraphXSmall @overrides={{this.o.hint}}>
            {{t "settings.version.description"}}
          </BstParagraphXSmall>
        </div>
        <BstSlider
          @value={{this.versionSliderValue}}
          @onChange={{this.updateVersion}}
          @min={{1}}
          @max={{40}}
          @step={{1}}
          @persistentThumb={{false}}
        />
      </div>
      <BstButton
        style={{htmlSafe "margin-top:16px;"}}
        @fullWidth={{true}}
        @kind="dangerSecondary"
        {{on "click" this.resetSettings}}
      >
        {{t "settings.reset"}}
      </BstButton>
    </div>
  </template>
}
