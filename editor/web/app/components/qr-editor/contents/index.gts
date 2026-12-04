import {
  BstBanner,
  BstButton,
  BstButtonDock,
  BstLabelLarge,
} from '@bipboys/basestrom';
import BstDialog from '@bipboys/basestrom/components/dialog/index';
import { fn } from '@ember/helper';
import { on } from '@ember/modifier';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { tracked } from '@glimmer/tracking';
import { and, eq } from 'ember-truth-helpers';
import { t } from 'ember-intl';
import type { IntlService } from 'ember-intl';
import type QrEditorService from 'showcase/services/qr-editor';
import {
  contentList,
  type ContentData,
  type ContentListItem,
  type ContentValidationResult,
} from 'showcase/types/qr-editor';
import {
  contentSchemas,
  type ContentComponent,
} from 'showcase/utils/content-schemas';
import ContentIcon from './content-icon';
import ContentsRendererComponent from './contents-renderer';
import './index.css';
import { cn, o } from './index.stylex';

const getBodyElement = (): Element => document.body;

export interface QrContentPanelSignature {
  Args: object;
  Element: HTMLDivElement;
}

export default class QrContentPanel extends Component<QrContentPanelSignature> {
  @service declare intl: IntlService;
  @service('qr-editor') declare qrEditor: QrEditorService;

  cn = cn;
  o = o;

  @tracked dialogOpen = false;
  @tracked showValidationHint = false;
  private dataSnapshot: Record<string, unknown> | null = null;

  get currentContentId(): string | null {
    return this.qrEditor.currentContentId;
  }

  get contentData(): Record<string, unknown> {
    return this.qrEditor.contentData;
  }

  get selectedContent(): ContentListItem | null {
    if (!this.currentContentId) return null;
    return contentList.find((c) => c.id === this.currentContentId) ?? null;
  }

  get currentData(): Record<string, unknown> | null {
    if (!this.currentContentId) return null;
    return (
      (this.contentData[this.currentContentId] as Record<string, unknown>) ||
      null
    );
  }

  get dialogHeading(): string {
    return this.selectedContent ? this.intl.t(this.selectedContent.title) : '';
  }

  get forceValidation(): boolean {
    return this.qrEditor.forceValidation;
  }

  get externalErrors(): Record<string, string> | null {
    return this.qrEditor.validationErrors;
  }

  /** Links and media content types. */
  get linksGroup(): ContentListItem[] {
    const ids = ['1', '17', '12', '13', '28', '29'];
    return contentList.filter((c) => ids.includes(c.id));
  }

  /** Contact and social media content types. */
  get contactsGroup(): ContentListItem[] {
    const ids = [
      '4',
      '3',
      '5',
      '6',
      '8',
      '24',
      '9',
      '25',
      '26',
      '27',
      '10',
      '11',
    ];
    return contentList.filter((c) => ids.includes(c.id));
  }

  /** Miscellaneous content types. */
  get miscGroup(): ContentListItem[] {
    const ids = ['14', '2', '15', '7'];
    return contentList.filter((c) => ids.includes(c.id));
  }

  /** Cryptocurrency content types. */
  get cryptoGroup(): ContentListItem[] {
    const ids = [
      '16',
      '18',
      '19',
      '30',
      '20',
      '21',
      '22',
      '23',
      '31',
      // '32',
      // '33',
    ];
    return contentList.filter((c) => ids.includes(c.id));
  }

  handleButtonClick = (id: string) => {
    this.qrEditor.selectContent(id);

    if (!this.contentData[id]) {
      const content = contentList.find((c) => c.id === id);
      if (content) {
        const defaultData = this.getDefaultData(content.component);
        this.qrEditor.updateContentData(defaultData);
      }
    }

    // Save snapshot of current data before editing
    const currentData = this.contentData[id];
    this.dataSnapshot = currentData
      ? JSON.parse(JSON.stringify(currentData))
      : null;

    this.dialogOpen = true;
  };

  handleContentChange = (data: ContentData) => {
    this.qrEditor.updateContentData(data);
    // Hide validation hint when user starts fixing
    if (this.showValidationHint) {
      this.showValidationHint = false;
    }
  };

  handleValidationChange = (result: ContentValidationResult) => {
    this.qrEditor.updateContentValidity(result.isValid, result.errors);
  };

  @action
  handleConfirm(): void {
    // Validate content synchronously before accepting
    const content = this.selectedContent;
    const data = this.currentData;

    if (content && data) {
      const schema = contentSchemas[content.component as ContentComponent];
      if (schema) {
        const result = schema.safeParse(data);
        if (!result.success) {
          // Show validation errors on fields and a hint banner
          this.qrEditor.triggerForceValidation();
          this.showValidationHint = true;

          // Focus the first errored field after the validation renders
          requestAnimationFrame(() => {
            requestAnimationFrame(() => {
              const dialog = document.querySelector('[role="dialog"]');
              if (dialog) {
                const firstInvalid = dialog.querySelector<HTMLElement>(
                  'input[aria-invalid="true"], textarea[aria-invalid="true"]'
                );
                if (firstInvalid) {
                  firstInvalid.focus();
                }
              }
            });
          });
          return;
        }
      }
    }

    this.showValidationHint = false;
    this.dataSnapshot = null;
    this.dialogOpen = false;
  }

  @action
  handleCancel(): void {
    // Restore snapshot data on cancel
    if (this.dataSnapshot && this.currentContentId) {
      this.qrEditor.updateContentData(
        this.dataSnapshot as unknown as ContentData
      );
    }
    this.showValidationHint = false;
    this.dataSnapshot = null;
    this.dialogOpen = false;
  }

  @action
  closeDialog(): void {
    this.handleCancel();
  }

  private getDefaultData = (component: string): ContentData => {
    switch (component) {
      case 'url':
        return { url: '' };
      case 'text':
        return { text: '' };
      case 'mail':
        return { email: '', subject: '', body: '' };
      case 'phone':
        return { phone: '' };
      case 'sms':
        return { phone: '', message: '' };
      case 'vcard':
        return {
          firstName: '',
          lastName: '',
          organization: '',
          phone: '',
          email: '',
          url: '',
          address: '',
        };
      case 'geolocation':
        return { latitude: '', longitude: '' };
      case 'telegram':
        return { username: '' };
      case 'whatsapp':
        return { phone: '', message: '' };
      case 'instagram':
      case 'tiktok':
      case 'linkedin':
      case 'dzen':
      case 'boosty':
        return { username: '' };
      case 'max':
        return { username: '' };
      case 'vk':
      case 'ok':
      case 'vkvideo':
      case 'rutube':
      case 'youtube':
        return { url: '' };
      case 'wifi':
        return { ssid: '', password: '', encryption: 'WPA', hidden: false };
      case 'event':
        return {
          title: '',
          location: '',
          startDate: '',
          endDate: '',
          description: '',
        };
      case 'crypto':
      case 'bitcoin':
      case 'ethereum':
      case 'usdt':
      case 'usdc':
      case 'solana':
      case 'tron':
      case 'litecoin':
      case 'bnb':
      case 'cardano':
        return { address: '', amount: '' };
      case 'xrp':
        return { address: '', amount: '', tag: '' };
      case 'ton':
        return { address: '', amount: '', comment: '' };
      default:
        return { url: '' };
    }
  };

  <template>
    <div id="contentlist" class="content-panel" ...attributes>
      <div class="content-panel__header">
        <div class={{this.cn.groupsRoot}}>
          <div class={{this.cn.group}}>
            <BstLabelLarge>{{t "qr.content.links"}}</BstLabelLarge>
            <div class={{this.cn.typeButtons}}>
              {{#each this.linksGroup as |item|}}
                <BstButton
                  @kind="secondary"
                  @size="small"
                  @overrides={{this.o.typeButton}}
                  @isSelected={{eq this.currentContentId item.id}}
                  {{on "click" (fn this.handleButtonClick item.id)}}
                >
                  <:startEnhancer>
                    <ContentIcon @id={{item.id}} @size="16px" />
                  </:startEnhancer>
                  <:default>{{t item.title}}</:default>
                </BstButton>
              {{/each}}
            </div>
          </div>

          <div class={{this.cn.group}}>
            <BstLabelLarge>{{t "qr.content.data"}}</BstLabelLarge>
            <div class={{this.cn.typeButtons}}>
              {{#each this.miscGroup as |item|}}
                <BstButton
                  @kind="secondary"
                  @size="small"
                  @overrides={{this.o.typeButton}}
                  @isSelected={{eq this.currentContentId item.id}}
                  {{on "click" (fn this.handleButtonClick item.id)}}
                >
                  <:startEnhancer>
                    <ContentIcon @id={{item.id}} @size="16px" />
                  </:startEnhancer>
                  <:default>{{t item.title}}</:default>
                </BstButton>
              {{/each}}
            </div>
          </div>

          <div class={{this.cn.group}}>
            <BstLabelLarge>{{t "qr.content.contacts"}}</BstLabelLarge>
            <div class={{this.cn.typeButtons}}>
              {{#each this.contactsGroup as |item|}}
                <BstButton
                  @kind="secondary"
                  @size="small"
                  @overrides={{this.o.typeButton}}
                  @isSelected={{eq this.currentContentId item.id}}
                  {{on "click" (fn this.handleButtonClick item.id)}}
                >
                  <:startEnhancer>
                    <ContentIcon @id={{item.id}} @size="16px" />
                  </:startEnhancer>
                  <:default>{{t item.title}}</:default>
                </BstButton>
              {{/each}}
            </div>
          </div>

          <div class={{this.cn.group}}>
            <BstLabelLarge>{{t "qr.content.crypto"}}</BstLabelLarge>
            <div class={{this.cn.typeButtons}}>
              {{#each this.cryptoGroup as |item|}}
                <BstButton
                  @kind="secondary"
                  @size="small"
                  @overrides={{this.o.typeButton}}
                  @isSelected={{eq this.currentContentId item.id}}
                  {{on "click" (fn this.handleButtonClick item.id)}}
                >
                  <:startEnhancer>
                    <ContentIcon @id={{item.id}} @size="16px" />
                  </:startEnhancer>
                  <:default>{{t item.title}}</:default>
                </BstButton>
              {{/each}}
            </div>
          </div>
        </div>
      </div>
    </div>

    {{#in-element (getBodyElement) insertBefore=null}}
      <BstDialog
        @isOpen={{this.dialogOpen}}
        @heading={{this.dialogHeading}}
        @onDismiss={{this.closeDialog}}
        @placement="center"
      >
        <:default>
          {{#if this.showValidationHint}}
            <BstBanner
              @overrides={{this.o.banner}}
              @kind="negative"
              @message={{t "qr.content.invalid"}}
            />
          {{/if}}
          {{#let
            this.selectedContent this.currentData
            as |content currentData|
          }}
            {{#if (and content currentData)}}
              <ContentsRendererComponent
                @component={{content.component}}
                @data={{currentData}}
                @onChange={{this.handleContentChange}}
                @onValidationChange={{this.handleValidationChange}}
                @forceValidation={{this.forceValidation}}
                @externalErrors={{this.externalErrors}}
              />
            {{/if}}
          {{/let}}
        </:default>
        <:buttonDock>
          <BstButtonDock>
            <:primaryAction>
              <BstButton @kind="primary" {{on "click" this.handleConfirm}}>
                {{t "common.add"}}
              </BstButton>
            </:primaryAction>
            <:dismissiveAction>
              <BstButton @kind="tertiary" {{on "click" this.handleCancel}}>
                {{t "common.cancel"}}
              </BstButton>
            </:dismissiveAction>
          </BstButtonDock>
        </:buttonDock>
      </BstDialog>
    {{/in-element}}
  </template>
}

declare module '@glint/ember-tsc/types' {
  export default interface Registry {
    QrContentPanel: typeof QrContentPanel;
  }
}
