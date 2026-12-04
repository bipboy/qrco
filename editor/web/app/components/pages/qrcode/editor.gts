import {
  BstButton,
  BstCard,
  BstParagraphSmall,
  BstSpinner,
} from '@bipboys/basestrom';
import type Owner from '@ember/owner';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { tracked } from '@glimmer/tracking';
import { t } from 'ember-intl';
import type { IntlService } from 'ember-intl';
import { eq } from 'ember-truth-helpers';
import MarkerEditor from 'showcase/components/marker-editor';
import QrcodeEditor from 'showcase/components/qr-editor';
import EmptyState from 'showcase/components/ui/empty-state/index.gts';
import type CapabilitiesService from 'showcase/services/capabilities';
import type QrEditorService from 'showcase/services/qr-editor';
import { cn, o } from './editor.stylex';

interface QrcodeEditorPageComponentSignature {
  Element: HTMLDivElement;
  Args: object;
}

type EditorState = 'loading' | 'ready' | 'no-webgpu' | 'error';

export default class QrcodeEditorPageComponent extends Component<QrcodeEditorPageComponentSignature> {
  @service declare intl: IntlService;
  @service('qr-editor') declare qrEditor: QrEditorService;
  @service declare capabilities: CapabilitiesService;

  @tracked state: EditorState = 'loading';
  @tracked errorMessage: string | null = null;

  constructor(owner: Owner, args: QrcodeEditorPageComponentSignature['Args']) {
    super(owner, args);
    this.initializeEditor();
  }

  cn = cn;

  private async initializeEditor(): Promise<void> {
    try {
      const webGPUSupported = await this.capabilities.checkWebGPU();
      if (!webGPUSupported) {
        this.state = 'no-webgpu';
        return;
      }

      await this.qrEditor.initialize();
      this.state = 'ready';
    } catch (err) {
      this.errorMessage =
        err instanceof Error
          ? err.message
          : this.intl.t('editor.error.unknown');
      this.state = 'error';
    }
  }

  get errorBody(): string {
    return this.errorMessage ?? this.intl.t('editor.error.load');
  }

  private isState = (s: EditorState): boolean => {
    return this.state === s;
  };

  <template>
    <div data-qrcode-editor-layout class={{this.cn.layout}} ...attributes>
      {{#if (this.isState "loading")}}
        <div class={{this.cn.centeredHost}}>
          <div class={{this.cn.loadingStack}}>
            <BstSpinner
              @size="medium"
              aria-label={{t "editor.loading.label"}}
            />
            <BstParagraphSmall @overrides={{o.loadingLabel}}>
              {{t "editor.loading"}}
            </BstParagraphSmall>
          </div>
        </div>

      {{else if (this.isState "no-webgpu")}}
        <div class={{this.cn.centeredHost}}>
          <div class={{this.cn.errorCard}}>
            <BstCard>
              <:body>
                <EmptyState
                  @title={{t "editor.webgpu.unsupported.title"}}
                  @message={{t "editor.webgpu.unsupported.message"}}
                />
              </:body>
            </BstCard>
          </div>
        </div>

      {{else if (this.isState "error")}}
        <div class={{this.cn.centeredHost}}>
          <div class={{this.cn.errorCard}}>
            <BstCard>
              <:body>
                <EmptyState
                  @title={{t "editor.error.title"}}
                  @message={{this.errorBody}}
                >
                  <:action>
                    <BstButton
                      @kind="secondary"
                      @shape="pill"
                      @size="small"
                      @href="/"
                    >
                      {{t "navigation.home"}}
                    </BstButton>
                  </:action>
                </EmptyState>
              </:body>
            </BstCard>
          </div>
        </div>

      {{else}}
        {{#if (eq this.qrEditor.editorMode "marker")}}
          <MarkerEditor />
        {{else}}
          <QrcodeEditor />
        {{/if}}
      {{/if}}
    </div>
  </template>
}

declare module '@glint/ember-tsc/types' {
  export default interface Registry {
    QrcodeEditorPage: typeof QrcodeEditorPageComponent;
  }
}
