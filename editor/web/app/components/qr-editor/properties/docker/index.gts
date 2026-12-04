import { BstButton } from '@bipboys/basestrom';
import { on } from '@ember/modifier';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { tracked } from '@glimmer/tracking';
import { t } from 'ember-intl';
import QrcoLogoComponent from 'showcase/components/qrco-logo/index.gts';
import type QrEditorService from 'showcase/services/qr-editor';
import { IconEdit, IconReset, IconSettings } from './icons.gts';
import { cn } from './index.stylex';

type TabType = 'fp' | 'modules' | 'none';

export interface QrEditorDockerSignature {
  Args: {
    onRandomize: () => void;
    onOpenContent?: () => void;
    onOpenProperties?: () => void;
  };
}

export default class QrEditorDocker extends Component<QrEditorDockerSignature> {
  @service('qr-editor') declare qrEditor: QrEditorService;

  cn = cn;

  @tracked currentTab: TabType = 'none';

  @action handleOpenContent(): void {
    this.args.onOpenContent?.();
  }

  @action handleOpenProperties(): void {
    this.args.onOpenProperties?.();
  }

  get contentChanged(): boolean {
    return this.qrEditor.contentChanged;
  }

  get autoUpdateCountdown(): number {
    return this.qrEditor.autoUpdateCountdown;
  }

  get generateButtonText(): string {
    if (this.contentChanged && this.autoUpdateCountdown > 0) {
      const minutes = Math.floor(this.autoUpdateCountdown / 60);
      const seconds = this.autoUpdateCountdown % 60;
      const timeStr = `${minutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}`;
      return `${this.qrEditor.intl.t('qr.update')} (${timeStr})`;
    }
    return this.qrEditor.intl.t('qr.generate');
  }

  @action requestGenerate(): void {
    this.qrEditor.cancelAutoUpdate();
    this.qrEditor.sendEvent({ type: 'GENERATE_QR' });
  }

  get isGenerating(): boolean {
    return this.qrEditor.isGenerating;
  }

  handleReset = (): void => {
    this.qrEditor.reset();
  };

  <template>
    <div class={{this.cn.root}}>
      <div class={{this.cn.bar}}>
        <div class={{this.cn.control}}>
          <div class={{this.cn.button}}>
            <BstButton
              @kind="secondary"
              @shape="square"
              aria-label={{t "qr.content.data"}}
              {{on "click" this.handleOpenContent}}
            >
              <IconEdit @size="16px" />
            </BstButton>
          </div>
          <div class={{this.cn.button}}>
            <BstButton
              @kind="secondary"
              @shape="square"
              aria-label={{t "properties.design"}}
              {{on "click" this.handleOpenProperties}}
            >
              <IconSettings @size="16px" />
            </BstButton>
          </div>

          <div class={{this.cn.button}}>
            <BstButton
              @kind="secondary"
              @shape="square"
              aria-label={{t "qr.reset"}}
              {{on "click" this.handleReset}}
            >
              <IconReset @size="16px" />
            </BstButton>
          </div>

          <div class={{this.cn.button}}>
            <BstButton
              @kind="primary"
              @disabled={{this.isGenerating}}
              {{on "click" this.requestGenerate}}
            >
              <:startEnhancer>
                <QrcoLogoComponent @theme="dark" @size={{20}} />
              </:startEnhancer>
              <:default>
                {{this.generateButtonText}}
              </:default>
            </BstButton>
          </div>
        </div>
      </div>
    </div>
  </template>
}
