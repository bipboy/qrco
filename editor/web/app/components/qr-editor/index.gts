import {
  BstButton,
  BstDrawer,
  BstHeadingXSmall,
  BstIconSettings,
  BstLabelXSmall,
} from '@bipboys/basestrom';
import { on } from '@ember/modifier';
import { action } from '@ember/object';
import { t } from 'ember-intl';
import type Owner from '@ember/owner';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { tracked } from '@glimmer/tracking';
import QrcoLogoComponent from 'showcase/components/qrco-logo/index.gts';
import type QrEditorService from 'showcase/services/qr-editor';
import type { QrSettings } from 'showcase/types/qr-editor';
import QrContentPanel from './contents/index.gts';
import './index.css';
import { o } from './index.stylex';
import { IconReset } from './properties/docker/icons.gts';
import QrEditorDocker from './properties/docker/index.gts';
import QrEditorProperties from './properties/index.gts';
import QrScreen from './screen/index.gts';

const getBodyElement = (): Element => document.body;

export interface QrEditorSignature {
  Args: {
    value?: string;
    onSettingsChange?: (settings: QrSettings) => void;
  };
  Element: HTMLDivElement;
}

type MobilePanel = 'content' | 'properties' | null;

export default class QrEditorComponent extends Component<QrEditorSignature> {
  @service('qr-editor') declare qrEditor: QrEditorService;

  @tracked drawerPanel: MobilePanel = null;
  @tracked showSettings = false;

  private unsubscribe: (() => void) | null = null;

  constructor(owner: Owner, args: QrEditorSignature['Args']) {
    super(owner, args);

    if (this.args.onSettingsChange) {
      this.unsubscribe = this.qrEditor.subscribeToSettings(
        this.args.onSettingsChange
      );
    }
  }

  willDestroy(): void {
    super.willDestroy();
    if (this.unsubscribe) {
      this.unsubscribe();
    }
  }

  private handleRandomClick = () => {
    void this.qrEditor.generateRandomDesign();
  };

  private getCurrentData = () => {
    const id = this.qrEditor.currentContentId;
    if (!id) return null;
    return this.qrEditor.contentData[id] || null;
  };

  @action
  openContentPanel(): void {
    if (this.isPanelHidden('content')) {
      this.drawerPanel = 'content';
    }
  }

  @action
  openPropertiesPanel(): void {
    if (this.isPanelHidden('properties')) {
      this.drawerPanel = 'properties';
    }
  }

  @action
  closeDrawer(): void {
    this.drawerPanel = null;
    if (this.isPanelHidden('properties')) {
      this.showSettings = false;
    }
  }

  get isDrawerOpen(): boolean {
    return this.drawerPanel !== null;
  }

  get isDrawerContent(): boolean {
    return this.drawerPanel === 'content';
  }

  private isPanelHidden(panel: 'content' | 'properties'): boolean {
    if (typeof window === 'undefined') return false;
    const width = window.innerWidth;
    if (panel === 'content') return width <= 1280;
    if (panel === 'properties') return width <= 890;
    return false;
  }

  @action
  toggleSettings(): void {
    if (this.isPanelHidden('properties')) {
      // On mobile: open/close settings in drawer
      if (this.showSettings && this.drawerPanel === 'properties') {
        this.drawerPanel = null;
        this.showSettings = false;
      } else {
        this.showSettings = true;
        this.drawerPanel = 'properties';
      }
    } else {
      this.showSettings = !this.showSettings;
    }
  }

  // ── Generate / reset (desktop header; mirrored on the mobile docker) ──

  get isGenerating(): boolean {
    return this.qrEditor.isGenerating;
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

  @action
  requestGenerate(): void {
    this.qrEditor.cancelAutoUpdate();
    this.qrEditor.sendEvent({ type: 'GENERATE_QR' });
  }

  @action
  handleReset(): void {
    this.qrEditor.reset();
  }

  <template>
    <div class="qre-grid">
      <div class="qre-header">
        <div class="qre-header__label">
          <BstHeadingXSmall>
            <:default>{{t "qr.title"}}</:default>
          </BstHeadingXSmall>
          <BstLabelXSmall>
            <:default>{{t "qr.model"}}</:default>
          </BstLabelXSmall>
        </div>
        <div class="qre-header__actions">
          <span class="qre-header__desktop-only">
            <BstButton
              @kind="tertiary"
              @size="small"
              {{on "click" this.handleReset}}
            >
              <:startEnhancer>
                <IconReset @size="20px" />
              </:startEnhancer>
              <:default>
                {{t "qr.reset"}}
              </:default>
            </BstButton>
          </span>
          <span class="qre-header__desktop-only">
            <BstButton
              @kind="primary"
              @size="small"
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
          </span>
          <BstButton
            @kind="secondary"
            @size="small"
            @isSelected={{this.showSettings}}
            {{on "click" this.toggleSettings}}
          >
            <BstIconSettings @size={{"20px"}} />
          </BstButton>
        </div>
      </div>
      <div class="qre-left">
        <div class="qre-scroll">
          <QrContentPanel />
        </div>
      </div>
      <div class="qre-center">
        <div class="qre-scroll">
          <div class="qre-center-inner">
            <QrScreen
              @contentData={{this.getCurrentData}}
              @contentType={{this.qrEditor.currentContentId}}
            />
          </div>
        </div>
      </div>
      <div class="qre-right">
        <div class="qre-scroll">
          <div class="qre-right-inner">
            <QrEditorProperties @showSettings={{this.showSettings}} />
          </div>
        </div>
      </div>
      <div class="qre-docker">
        <QrEditorDocker
          @onRandomize={{this.handleRandomClick}}
          @onOpenContent={{this.openContentPanel}}
          @onOpenProperties={{this.openPropertiesPanel}}
        />
      </div>
    </div>

    {{#in-element (getBodyElement) insertBefore=null}}
      <BstDrawer
        @isOpen={{this.isDrawerOpen}}
        @onClose={{this.closeDrawer}}
        @anchor="bottom"
        @size="full"
        @overrides={{o.drawer}}
      >
        {{#if this.isDrawerContent}}
          <QrContentPanel />
        {{else}}
          <QrEditorProperties
            @showSettings={{this.showSettings}}
            @inDrawer={{true}}
          />
        {{/if}}
      </BstDrawer>
    {{/in-element}}
  </template>
}

declare module '@glint/ember-tsc/types' {
  export default interface Registry {
    QrcodeEditor: typeof QrEditorComponent;
  }
}
