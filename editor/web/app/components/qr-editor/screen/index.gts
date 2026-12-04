import { BstCard, BstDivider, BstLabelMedium } from '@bipboys/basestrom';
import { action } from '@ember/object';
import type Owner from '@ember/owner';
import { service } from '@ember/service';
import { htmlSafe } from '@ember/template';
import { t } from 'ember-intl';
import Component from '@glimmer/component';
import { tracked } from '@glimmer/tracking';
import type QrEditorService from '../../../services/qr-editor';
import type { ContentData, QrCodeInfo } from '../../../types/qr-editor';
import QrExportPanel from '../properties/export/index';
import LogoUpload from '../properties/logo-upload/index.gts';
import QrDisplay from './display';
import './index.css';

export interface QrScreenSignature {
  Args: {
    contentData?: unknown;
    contentType?: string | null;
  };
}

type TabType = 'display' | 'settings';

export default class QrScreen extends Component<QrScreenSignature> {
  @service('qr-editor') declare qrEditor: QrEditorService;

  @tracked currentTab: TabType = 'display';
  @tracked qrDataUrl: string | null = null;
  @tracked qrInfo: QrCodeInfo | null = null;
  @tracked lastGeneratedBlob: Blob | null = null;

  private unsubscribeFromMachine?: () => void;

  get isGenerating(): boolean {
    return this.qrEditor.isGenerating;
  }

  get error(): string | null {
    return this.qrEditor.error;
  }

  contentDataFn = (): ContentData | null => {
    const data = this.args.contentData;
    if (typeof data === 'function' && data instanceof Function) {
      return (data as () => ContentData | null)();
    }
    return data as ContentData | null;
  };

  constructor(owner: Owner, args: QrScreenSignature['Args']) {
    super(owner, args);

    this.unsubscribeFromMachine = this.qrEditor.subscribeToMachineState(
      (context) => {
        if (!context.hasGeneratedQr && this.qrDataUrl) {
          URL.revokeObjectURL(this.qrDataUrl);
          this.qrDataUrl = null;
          this.qrInfo = null;
          this.lastGeneratedBlob = null;
          this.qrEditor.clearQrResult();
        }
      }
    );
  }

  @action
  setQrState(state: {
    qrDataUrl: string | null;
    qrInfo: QrCodeInfo | null;
    lastGeneratedBlob: Blob | null;
  }): void {
    this.qrDataUrl = state.qrDataUrl;
    this.qrInfo = state.qrInfo;
    this.lastGeneratedBlob = state.lastGeneratedBlob;
    this.qrEditor.updateQrResult(state.qrDataUrl, state.lastGeneratedBlob);
  }

  willDestroy(): void {
    super.willDestroy();
    if (this.qrDataUrl) {
      URL.revokeObjectURL(this.qrDataUrl);
    }
    this.unsubscribeFromMachine?.();
  }

  <template>
    <div class="qr-screen">
      <div class="qr-screen__inner">
        <BstCard>
          <QrDisplay
            @data={{this.contentDataFn}}
            @qrDataUrl={{this.qrDataUrl}}
            @qrInfo={{this.qrInfo}}
            @lastGeneratedBlob={{this.lastGeneratedBlob}}
            @onStateChange={{this.setQrState}}
          />
          <BstDivider
            @size="cell"
            style={{htmlSafe "margin-top:24px; margin-bottom:24px;"}}
          />
          <BstLabelMedium style={{htmlSafe "margin-bottom:16px;"}}>{{t
              "qr.download"
            }}</BstLabelMedium>
          <QrExportPanel />
          <BstDivider
            @size="cell"
            style={{htmlSafe "margin-top:24px; margin-bottom:24px;"}}
          />
          <BstLabelMedium style={{htmlSafe "margin-bottom:16px;"}}>{{t
              "qr.logo"
            }}</BstLabelMedium>
          <LogoUpload />
        </BstCard>
      </div>
    </div>
  </template>
}
