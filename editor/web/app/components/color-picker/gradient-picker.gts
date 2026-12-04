import { on } from '@ember/modifier/on';
import { action } from '@ember/object';
import type Owner from '@ember/owner';
import didInsert from '@ember/render-modifiers/modifiers/did-insert';
import { htmlSafe } from '@ember/template';
import { service } from '@ember/service';
import {
  autoUpdate,
  computePosition,
  flip,
  offset,
  shift,
  size,
} from '@floating-ui/dom';
import Component from '@glimmer/component';
import { tracked } from '@glimmer/tracking';
import { t } from 'ember-intl';
import type { IntlService } from 'ember-intl';
import { formatRgb, parse } from 'culori';
import { modifier } from 'ember-modifier';
import { eq } from 'ember-truth-helpers';
import ColorPickerBody from './body.gts';
import { cn as gpCn } from './gradient-picker.stylex';
import GradientStopsBar from './gradient-stops-bar.gts';
import {
  type GradientStop,
  type GradientValue,
  sortStops,
} from './gradient-types.ts';
import './popover.css';
import CpIconButton from './primitives/icon-button.gts';
import CpIcon from './primitives/icon.gts';
import popoverModal from './primitives/popover-modal.ts';
import CpSegmented, { type SegmentedOption } from './primitives/segmented.gts';
import CpSlider from './primitives/slider.gts';
import { cn as theme } from './theme.stylex';

const getBodyElement = (): Element => document.body;

/**
 * Solid + gradient color picker.
 *
 * Domain-free: the gradient is the picker's own `GradientValue` (arbitrary
 * positioned stops). A host adapts its model via an adapter at the call site
 * (see properties/design/gradient-adapter.ts for the QR contract).
 */
export interface GradientPickerSignature {
  Args: {
    // Solid mode
    color: string;
    onColorUpdate: (color: string) => void;
    onColorReset?: () => void;
    // Gradient mode
    gradient: GradientValue;
    onGradientUpdate: (value: GradientValue) => void;
    onGradientReset?: () => void;
    // Common
    mode: 'solid' | 'gradient';
    onModeChange: (mode: 'solid' | 'gradient') => void;
    label?: string;
    disabled?: boolean;
  };
  Element: HTMLButtonElement;
}

export default class GradientPicker extends Component<GradientPickerSignature> {
  @service declare intl: IntlService;

  cn = gpCn;
  theme = theme;

  @tracked isOpen = false;
  @tracked private selectedStop = 0;

  // Debounced angle for slider
  @tracked private localAngleDegrees = 0;
  private angleDebounceTimer: number | null = null;

  private pickerElement?: HTMLDivElement;
  private buttonElement?: HTMLButtonElement;

  constructor(owner: Owner, args: GradientPickerSignature['Args']) {
    super(owner, args);
  }

  willDestroy(): void {
    super.willDestroy();
    if (this.angleDebounceTimer) {
      clearTimeout(this.angleDebounceTimer);
    }
  }

  // ── Popover positioning ──

  anchorPositioning = modifier((element: HTMLElement) => {
    this.pickerElement = element as HTMLDivElement;
    if (!this.buttonElement || !this.pickerElement) return;

    let cancelled = false;
    const cleanup = autoUpdate(this.buttonElement, this.pickerElement, () => {
      if (!this.buttonElement || !this.pickerElement) return;
      computePosition(this.buttonElement, this.pickerElement, {
        strategy: 'fixed',
        placement: 'bottom-end',
        middleware: [
          offset(8),
          flip(),
          shift({ padding: 10 }),
          // Constrain the popover to the space that's actually available so
          // it never spills off small / mobile viewports. The body becomes
          // scrollable (overflow-y: auto in gradient-picker.stylex) when
          // content is taller than the room we have.
          size({
            padding: 10,
            apply({ availableWidth, availableHeight, elements }) {
              Object.assign(elements.floating.style, {
                maxWidth: `${Math.max(0, availableWidth)}px`,
                maxHeight: `${Math.max(0, availableHeight)}px`,
              });
            },
          }),
        ],
      }).then(({ x, y }) => {
        if (cancelled || !this.pickerElement) return;
        Object.assign(this.pickerElement.style, {
          left: `${x}px`,
          top: `${y}px`,
        });
      });
    });
    return () => {
      cancelled = true;
      cleanup();
    };
  });

  // ── Popover actions ──

  @action
  private onToggle(): void {
    if (this.args.disabled) return;
    this.isOpen = !this.isOpen;
  }

  @action
  private onClose(): void {
    this.isOpen = false;
  }

  @action
  private registerAnchor(element: HTMLButtonElement): void {
    this.buttonElement = element;
  }

  @action
  private onReset(): void {
    if (this.args.mode === 'solid') {
      this.args.onColorReset?.();
    } else {
      this.args.onGradientReset?.();
      this.selectedStop = 0;
    }
    this.isOpen = false;
  }

  // ── Tab switching ──

  get modeOptions(): ReadonlyArray<SegmentedOption<'solid' | 'gradient'>> {
    return [
      { value: 'solid', label: this.intl.t('color.mode.solid') },
      { value: 'gradient', label: this.intl.t('color.mode.gradient') },
    ];
  }

  get typeOptions(): ReadonlyArray<SegmentedOption<'linear' | 'radial'>> {
    return [
      { value: 'linear', label: this.intl.t('color.gradient.linear') },
      { value: 'radial', label: this.intl.t('color.gradient.radial') },
    ];
  }

  @action
  private handleModeChange(mode: string): void {
    this.args.onModeChange(mode === 'gradient' ? 'gradient' : 'solid');
  }

  // ── Gradient state helpers ──

  /** Emit a new GradientValue derived from the current one. */
  private emitGradient(updates: Partial<GradientValue>): void {
    this.args.onGradientUpdate({ ...this.args.gradient, ...updates });
  }

  get stops(): GradientStop[] {
    return this.args.gradient.stops;
  }

  get selectedIndex(): number {
    return Math.max(0, Math.min(this.selectedStop, this.stops.length - 1));
  }

  get selectedColor(): string {
    return this.stops[this.selectedIndex]?.color ?? '#000000';
  }

  @action
  handleStopSelect(index: number): void {
    this.selectedStop = index;
  }

  @action
  handleStopsChange(stops: GradientStop[], selectedIndex: number): void {
    this.selectedStop = selectedIndex;
    this.emitGradient({ stops });
  }

  /** Update the color of the currently selected stop. */
  @action
  handleSelectedColorUpdate(color: string): void {
    const index = this.selectedIndex;
    const stops = this.stops.map((s, i) => (i === index ? { ...s, color } : s));
    this.emitGradient({ stops });
  }

  @action
  handleGradientTypeChange(type: string): void {
    this.emitGradient({ type: type === 'radial' ? 'radial' : 'linear' });
  }

  /** CpSlider emits a plain number. We debounce updates to avoid firing
   *  per-pixel re-renders while dragging. */
  @action handleAngleChange(degrees: number): void {
    this.localAngleDegrees = degrees;

    if (this.angleDebounceTimer) {
      clearTimeout(this.angleDebounceTimer);
    }
    this.angleDebounceTimer = window.setTimeout(() => {
      const radians = (degrees * Math.PI) / 180;
      this.emitGradient({ angle: radians });
      this.angleDebounceTimer = null;
    }, 150);
  }

  @action handleRadialRatioSlider(ratio: number): void {
    this.emitGradient({ radialRatio: ratio });
  }

  // ── Computed: gradient tab ──

  get gradientType(): 'linear' | 'radial' {
    return this.args.gradient.type === 'radial' ? 'radial' : 'linear';
  }

  get angleDegrees(): number {
    if (this.angleDebounceTimer) {
      return this.localAngleDegrees;
    }
    const radians = this.args.gradient.angle ?? 0;
    return Math.round((radians * 180) / Math.PI);
  }

  get radialRatio(): number {
    return this.args.gradient.radialRatio ?? 100;
  }

  get angleDisplay(): string {
    return `${this.angleDegrees}°`;
  }

  get radialRatioDisplay(): string {
    return `${this.radialRatio}%`;
  }

  // ── Computed: trigger button ──

  get swatchStyle() {
    if (this.args.mode === 'gradient') {
      return this.gradientSwatchStyle;
    }
    const parsed = parse(this.args.color);
    if (!parsed) return htmlSafe('background-color: transparent;');
    return htmlSafe(`background-color: ${formatRgb(parsed)};`);
  }

  private get gradientSwatchStyle() {
    const g = this.args.gradient;
    const colors = sortStops(g.stops)
      .map((s) => `${this.toRgbString(s.color)} ${s.position}%`)
      .join(', ');

    if (g.type === 'radial') {
      return htmlSafe(`background: radial-gradient(circle, ${colors});`);
    }
    // Convert renderer angle (0=right, π/2=down) to CSS angle (0=up, 90deg=right)
    const rendererDeg = Math.round(((g.angle ?? 0) * 180) / Math.PI);
    const cssDeg = 90 + rendererDeg;
    return htmlSafe(`background: linear-gradient(${cssDeg}deg, ${colors});`);
  }

  private toRgbString(color: string): string {
    const parsed = parse(color);
    if (!parsed) return 'transparent';
    return formatRgb(parsed);
  }

  get bgLargeStyle() {
    return htmlSafe(
      'background-image: conic-gradient(from 90deg at 50% 50%, #d9d9d9 25%, #fff 0, #fff 50%, #d9d9d9 0, #d9d9d9 75%, #fff 0); background-size: 10px 10px;'
    );
  }

  get anchorClass(): string | undefined {
    return this.args.disabled ? this.cn.anchorDisabled : this.cn.anchor;
  }

  get labelClass(): string | undefined {
    return this.args.disabled ? this.cn.labelDisabled : this.cn.label;
  }

  <template>
    <div class="{{this.anchorClass}} {{this.theme.themeBridge}}">
      <div class={{this.cn.anchorButton}}>
        <button
          ...attributes
          class={{this.cn.triggerButton}}
          type="button"
          disabled={{@disabled}}
          {{on "click" this.onToggle}}
          {{didInsert this.registerAnchor}}
        >
          <div class={{this.cn.swatchWrap}}>
            <div class={{this.cn.swatchSurface}} style={{this.bgLargeStyle}} />
          </div>
          <div class={{this.cn.swatchWrap}}>
            <div class={{this.cn.swatchSurface}} style={{this.swatchStyle}} />
          </div>
        </button>
      </div>
      {{#if @label}}
        <span class={{this.labelClass}}>{{@label}}</span>
      {{/if}}
    </div>

    {{#if this.isOpen}}
      {{#in-element (getBodyElement) insertBefore=null}}
        <div
          data-cp-backdrop="true"
          class={{this.cn.backdrop}}
          {{on "click" this.onToggle}}
        />
        <div
          data-cp-popover="true"
          class="{{this.cn.popover}} {{this.theme.themeBridge}}"
          role="dialog"
          aria-modal="true"
          aria-label={{t "color.gradient.choose"}}
          tabindex="-1"
          {{this.anchorPositioning}}
          {{popoverModal onClose=this.onClose}}
        >
          {{! ── Header: mode tabs + reset ── }}
          <div class={{this.cn.popoverHeader}}>
            <div class={{this.cn.modeButtons}}>
              <CpSegmented
                @options={{this.modeOptions}}
                @value={{@mode}}
                @onChange={{this.handleModeChange}}
                @ariaLabel={{t "color.fillMode"}}
              />
            </div>
            <CpIconButton
              aria-label={{t "color.reset"}}
              {{on "click" this.onReset}}
            >
              <CpIcon @size="14px">
                <path
                  d="M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5"
                  stroke="currentColor"
                  stroke-width="2"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  fill="none"
                />
              </CpIcon>
            </CpIconButton>
          </div>

          {{! ── Tab: Solid (reuses ColorPickerBody) ── }}
          {{#if (eq @mode "solid")}}
            <ColorPickerBody @value={{@color}} @onUpdate={{@onColorUpdate}} />
          {{/if}}

          {{! ── Tab: Gradient ── }}
          {{#if (eq @mode "gradient")}}
            <div class={{this.cn.tabContent}}>
              {{! Editable stops bar - drag to move, click track to add,
                  double-click / Delete to remove. }}
              <GradientStopsBar
                @stops={{this.stops}}
                @selectedIndex={{this.selectedIndex}}
                @onSelect={{this.handleStopSelect}}
                @onChange={{this.handleStopsChange}}
              />

              {{! Gradient type - picker's own segmented control }}
              <div class={{this.cn.tabSettings}}>
                <CpSegmented
                  @options={{this.typeOptions}}
                  @value={{this.gradientType}}
                  @onChange={{this.handleGradientTypeChange}}
                  @ariaLabel={{t "color.gradient.type"}}
                />

                {{! Linear: angle slider }}
                {{#if (eq this.gradientType "linear")}}
                  <div class={{this.cn.tabAngleRow}}>
                    <CpSlider
                      @label={{t "color.gradient.angle"}}
                      @displayValue={{this.angleDisplay}}
                      @ariaLabel={{t "color.gradient.angleAria"}}
                      @value={{this.angleDegrees}}
                      @onChange={{this.handleAngleChange}}
                      @min={{0}}
                      @max={{360}}
                      @step={{1}}
                    />
                  </div>
                {{/if}}

                {{! Radial: ratio slider }}
                {{#if (eq this.gradientType "radial")}}
                  <div class={{this.cn.tabRatioRow}}>
                    <CpSlider
                      @label={{t "color.gradient.ratio"}}
                      @displayValue={{this.radialRatioDisplay}}
                      @ariaLabel={{t "color.gradient.radialRatioAria"}}
                      @value={{this.radialRatio}}
                      @onChange={{this.handleRadialRatioSlider}}
                      @min={{10}}
                      @max={{800}}
                      @step={{10}}
                    />
                  </div>
                {{/if}}
              </div>

              {{! Full color editor for the selected stop. }}
              <ColorPickerBody
                @value={{this.selectedColor}}
                @onUpdate={{this.handleSelectedColorUpdate}}
              />
            </div>
          {{/if}}
        </div>
      {{/in-element}}
    {{/if}}
  </template>
}
