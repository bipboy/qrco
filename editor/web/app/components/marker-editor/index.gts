import {
  BstBanner,
  BstButton,
  BstButtonDock,
  BstCard,
  BstDivider,
  BstDrawer,
  BstFileUploader,
  BstIconChevronLeft,
  BstIconInfo,
  BstIconSettings,
  BstInput,
  BstLabelMedium,
  BstLabelSmall,
} from '@bipboys/basestrom';
import { on } from '@ember/modifier';
import { action } from '@ember/object';
import { service } from '@ember/service';
import { htmlSafe } from '@ember/template';
import Component from '@glimmer/component';
import { tracked } from '@glimmer/tracking';
import { t } from 'ember-intl';
import type MarkerEditorService from 'showcase/services/marker-editor';
import { MAX_MARKER_NAME_LENGTH } from 'showcase/services/marker-editor';
import MarkerControls from './controls';
import MarkerGrid from './grid';
import './index.css';
import { markerLayout, o as markerOverrides } from './index.stylex';
import MarkerInstructions from './instructions';

const getBodyElement = (): Element => document.body;

type MobilePanel = 'instructions' | 'controls' | null;

/**
 * Custom finder-marker editor - the editor's second mode. Reuses the editor's
 * three-pane shape: instructions (left), the finder placement canvas + upload +
 * create (center), and transform controls (right). Produces a marker asset;
 * corner assignment stays with the main QR editor.
 *
 * Responsive behaviour mirrors the QR editor exactly: the grid-template drops
 * the left column at ≤1280px and the right at ≤890px, and the matching panels
 * are hidden by the same `display:none` breakpoints. The hidden panels are
 * reachable through the header drawer triggers (which surface at the same
 * widths via CSS), so no viewport JS is needed.
 */
export default class MarkerEditor extends Component {
  @service('marker-editor') declare markerEditor: MarkerEditorService;

  o = markerOverrides;

  @tracked uploadError: string | null = null;
  @tracked drawerPanel: MobilePanel = null;

  /** Max characters allowed in the marker name input. */
  maxNameLength = MAX_MARKER_NAME_LENGTH;

  get statusLabel(): string {
    const intl = this.markerEditor.qrEditor.intl;
    if (!this.markerEditor.svg) return intl.t('marker.status.upload');
    if (this.markerEditor.isBusy) return intl.t('marker.status.processing');
    if (this.markerEditor.isValidating) return intl.t('marker.status.checking');
    if (!this.markerEditor.isPlaced) return intl.t('marker.status.notPlaced');
    if (!this.markerEditor.isValidated)
      return intl.t('marker.status.notChecked');
    return intl.t(
      this.markerEditor.isScannable
        ? 'marker.status.scans'
        : 'marker.status.notScans'
    );
  }

  get saveDisabled(): boolean {
    return !this.markerEditor.canSave || this.markerEditor.isValidating;
  }

  /** The check action is enabled once artwork is placed and nothing is in flight. */
  get checkDisabled(): boolean {
    return (
      !this.markerEditor.isPlaced ||
      this.markerEditor.isBusy ||
      this.markerEditor.isValidating
    );
  }

  /** Show the green "scans" banner only for a fresh, passing check. */
  get showScannableBanner(): boolean {
    return this.markerEditor.isValidated && this.markerEditor.isScannable;
  }

  /**
   * Single banner state: picks the highest-priority message to show.
   * Priority: uploadError > service error > problems > positive validation.
   */
  get bannerKind(): 'negative' | 'warning' | 'positive' {
    if (this.uploadError) return 'negative';
    if (this.markerEditor.error) return 'warning';
    if (this.markerEditor.problems.length > 0) return 'negative';
    return 'positive';
  }

  get bannerMessage(): string | null {
    if (this.uploadError) return this.uploadError;
    if (this.markerEditor.error) return this.markerEditor.error;
    if (this.markerEditor.problems.length > 0) {
      return this.markerEditor.problems.join(' ');
    }
    if (this.showScannableBanner) {
      return this.markerEditor.qrEditor.intl.t('marker.status.saved');
    }
    return null;
  }

  get bannerActionLabel(): string | undefined {
    return this.uploadError
      ? this.markerEditor.qrEditor.intl.t('common.hide')
      : undefined;
  }

  get bannerAction(): (() => void) | undefined {
    return this.uploadError ? this.clearUploadError : undefined;
  }

  /** Header action label reflects create-vs-edit. */
  get saveLabel(): string {
    return this.markerEditor.qrEditor.intl.t(
      this.markerEditor.editingId ? 'common.save' : 'common.add'
    );
  }

  /** Nothing to reset until something has been loaded or changed. */
  get resetDisabled(): boolean {
    return this.markerEditor.svg === null;
  }

  get fileUploaderLocale() {
    return {
      dropFilesToUpload:
        this.markerEditor.qrEditor.intl.t('marker.upload.drop'),
      or: this.markerEditor.qrEditor.intl.t('marker.upload.or'),
      browseFiles: this.markerEditor.qrEditor.intl.t('marker.upload.browse'),
      retry: this.markerEditor.qrEditor.intl.t('marker.upload.retry'),
      cancel: this.markerEditor.qrEditor.intl.t('marker.upload.cancel'),
    };
  }

  get uploaderError(): string | undefined {
    return this.uploadError ?? undefined;
  }

  // ── Drawer logic ──────────────────────────────────────────────────

  get isDrawerOpen(): boolean {
    return this.drawerPanel !== null;
  }

  get isDrawerInstructions(): boolean {
    return this.drawerPanel === 'instructions';
  }

  get isDrawerControls(): boolean {
    return this.drawerPanel === 'controls';
  }

  @action
  openInstructionsPanel(): void {
    this.drawerPanel = 'instructions';
  }

  @action
  openControlsPanel(): void {
    this.drawerPanel = 'controls';
  }

  @action
  closeDrawer(): void {
    this.drawerPanel = null;
  }

  // ── File / form actions ───────────────────────────────────────────

  @action
  handleFileDrop(accepted: File[], _rejected: File[]): void {
    const file = accepted[0];
    if (!file) return;
    this.uploadError = null;
    void (async () => {
      const error = await this.markerEditor.handleFile(file);
      if (error) this.uploadError = error;
    })();
  }

  @action
  handleNameChange(event: Event): void {
    this.markerEditor.setName((event.target as HTMLInputElement).value);
  }

  @action
  clearUploadError(): void {
    this.uploadError = null;
  }

  @action
  handleSave(): void {
    void this.markerEditor.save();
  }

  /** Show Duplicate whenever a marker is loaded; it stays visible after a
   * duplicate so several numbered copies can be spun off in a row. */
  get canDuplicate(): boolean {
    return this.markerEditor.svg !== null;
  }

  @action
  handleDuplicate(): void {
    this.markerEditor.duplicate();
  }

  @action
  handleCheck(): void {
    void this.markerEditor.validate();
  }

  @action
  handleReset(): void {
    this.uploadError = null;
    this.markerEditor.reset();
  }

  <template>
    <div class="mre-grid">
      <div class="mre-header">
        <BstButton
          @kind="secondary"
          @size="small"
          aria-label={{t "marker.back"}}
          {{on "click" this.markerEditor.cancel}}
        >
          <:startEnhancer>
            <BstIconChevronLeft @size="16px" />
          </:startEnhancer>
          <:default>{{t "marker.back"}}</:default>
        </BstButton>
        <div class="mre-header__actions">
          <BstButton
            @kind="tertiary"
            @size="small"
            @disabled={{this.resetDisabled}}
            {{on "click" this.handleReset}}
          >
            {{t "marker.reset"}}
          </BstButton>
          {{#if this.canDuplicate}}
            <BstButton
              @kind="secondary"
              @size="small"
              {{on "click" this.handleDuplicate}}
            >
              {{t "marker.duplicate"}}
            </BstButton>
          {{/if}}
          <BstButton
            @kind="primary"
            @size="small"
            @disabled={{this.saveDisabled}}
            {{on "click" this.handleSave}}
          >
            {{this.saveLabel}}
          </BstButton>
        </div>

        {{! Second row: drawer triggers. Each is shown by CSS at the breakpoint
            where its panel leaves the grid (1280 → left, 890 → right). }}
        <div class="mre-drawer-triggers">
          <span class="mre-trigger-left">
            <BstButton
              @kind="secondary"
              @size="small"
              @isSelected={{this.isDrawerInstructions}}
              {{on "click" this.openInstructionsPanel}}
            >
              <BstIconInfo @size="16px" />
            </BstButton>
          </span>
          <span class="mre-trigger-right">
            <BstButton
              @kind="secondary"
              @size="small"
              @isSelected={{this.isDrawerControls}}
              {{on "click" this.openControlsPanel}}
            >
              <BstIconSettings @size="16px" />
            </BstButton>
          </span>
        </div>
      </div>

      <div class="mre-left">
        <div class="mre-scroll">
          <MarkerInstructions />
        </div>
      </div>

      <div class="mre-center">
        <div class="mre-scroll">
          <div class="mre-center-inner">
            <BstCard>
              <div class="marker-layout__row">
                <BstLabelSmall>{{this.statusLabel}}</BstLabelSmall>

                <BstButton
                  @kind="secondary"
                  @size="small"
                  @disabled={{this.checkDisabled}}
                  {{on "click" this.handleCheck}}
                >
                  {{t "marker.checkScannability"}}
                </BstButton>
              </div>

              <MarkerGrid @pattern={{this.markerEditor.pattern}} />

              {{#if this.bannerMessage}}
                <BstBanner
                  @kind={{this.bannerKind}}
                  @message={{this.bannerMessage}}
                  @actionLabel={{this.bannerActionLabel}}
                  @onActionClick={{this.bannerAction}}
                  @overrides={{this.o.banner}}
                />
              {{/if}}

              <BstDivider
                @size="cell"
                style={{htmlSafe "margin-top:24px; margin-bottom:24px;"}}
              />

              <BstLabelMedium style={{htmlSafe "margin-bottom:16px;"}}>{{t
                  "marker.name"
                }}</BstLabelMedium>

              <BstInput
                @value={{this.markerEditor.name}}
                @placeholder={{t "marker.name.placeholder"}}
                @size="compact"
                @maxLength={{this.maxNameLength}}
                @onChange={{this.handleNameChange}}
                style={{htmlSafe "margin-bottom:32px;"}}
              />

              <BstFileUploader
                @accept="image/svg+xml,.svg"
                @onDrop={{this.handleFileDrop}}
                @errorMessage={{this.uploaderError}}
                @onRetry={{this.clearUploadError}}
                @locale={{this.fileUploaderLocale}}
              />
            </BstCard>
          </div>
        </div>
      </div>

      <div class="mre-right">
        <div class="mre-scroll">
          <div class="mre-right-inner">
            <div class={{markerLayout.card}}>
              <MarkerControls />
            </div>
          </div>
        </div>
      </div>

      {{! Mobile-only bottom action bar (≤890): the header actions move here so
          the primary action stays at thumb reach and the header stays slim. }}
      <div class="mre-dock">
        <BstButtonDock>
          <:secondaryActions>
            {{#if this.canDuplicate}}
              <BstButton
                @kind="secondary"
                @size="small"
                {{on "click" this.handleDuplicate}}
              >
                {{t "marker.duplicate"}}
              </BstButton>
            {{/if}}
          </:secondaryActions>
          <:primaryAction>
            <BstButton
              @kind="primary"
              @size="small"
              @disabled={{this.saveDisabled}}
              {{on "click" this.handleSave}}
            >
              {{this.saveLabel}}
            </BstButton>
          </:primaryAction>
          <:dismissiveAction>
            <BstButton
              @kind="secondary"
              @size="small"
              @disabled={{this.resetDisabled}}
              {{on "click" this.handleReset}}
            >
              {{t "marker.reset"}}
            </BstButton>
          </:dismissiveAction>
        </BstButtonDock>
      </div>
    </div>

    {{#in-element (getBodyElement) insertBefore=null}}
      <BstDrawer
        @isOpen={{this.isDrawerOpen}}
        @onClose={{this.closeDrawer}}
        @anchor="bottom"
        @size="full"
        @overrides={{this.o.drawer}}
      >
        {{#if this.isDrawerInstructions}}
          <MarkerInstructions />
        {{else}}
          <MarkerControls />
        {{/if}}
      </BstDrawer>
    {{/in-element}}
  </template>
}

declare module '@glint/ember-tsc/types' {
  export default interface Registry {
    MarkerEditor: typeof MarkerEditor;
  }
}
