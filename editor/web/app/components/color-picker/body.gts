import { fn } from '@ember/helper';
import { on } from '@ember/modifier/on';
import { action } from '@ember/object';
import type Owner from '@ember/owner';
import { htmlSafe } from '@ember/template';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { tracked } from '@glimmer/tracking';
import { t } from 'ember-intl';
import type { IntlService } from 'ember-intl';
import { converter, formatRgb, parse } from 'culori';
import { modifier } from 'ember-modifier';
import ColorInputs from './color-inputs.gts';
import { cn } from './index.stylex';
import CpIconButton from './primitives/icon-button.gts';
import CpIcon from './primitives/icon.gts';
import './thumbs.css';

const PRESET_COLORS: string[] = [
  '#000000',
  '#FFFFFF',
  '#EF4444',
  '#F97316',
  '#F59E0B',
  '#EAB308',
  '#22C55E',
  '#10B981',
  '#14B8A6',
  '#06B6D4',
  '#3B82F6',
  '#6366F1',
  '#8B5CF6',
  '#A855F7',
  '#EC4899',
  '#F43F5E',
  '#6B7280',
  '#9CA3AF',
  '#D1D5DB',
  '#111827',
];

const RECENT_COLORS_KEY = 'qrco-recent-colors';
const MAX_RECENT_COLORS = 18;

export interface ColorPickerBodySignature {
  Args: {
    value: string;
    onUpdate: (value: string) => void;
    onReset?: () => void;
    /**
     * When true, shows a "no color" swatch that sets full transparency.
     * Off by default: "none" is a paint-level concept, not a property of a
     * color, and a transparent module/finder would render an invisible code.
     * Opt in only where an empty paint is meaningful (e.g. the background).
     */
    allowNone?: boolean;
  };
  Element: HTMLDivElement;
}

const toHsv = converter('hsv');
const toOklch = converter('oklch');

const clamp01 = (n: number): number => Math.max(0, Math.min(1, n));

export default class ColorPickerBody extends Component<ColorPickerBodySignature> {
  @service declare intl: IntlService;

  cn = cn;

  @tracked isDragging = false;
  @tracked hsvH = 0;
  @tracked hsvS = 1;
  @tracked hsvV = 1;
  @tracked alpha = 1;
  @tracked recentColors: string[] = [];

  private lastSyncedValue = '';

  /** Grid element captured on pointer-down, used for rect math + capture. */
  private gridEl?: HTMLElement;
  /** Coalesces high-frequency pointer/slider input into one emit per frame. */
  private rafId: number | null = null;
  private pendingPointer: { clientX: number; clientY: number } | null = null;

  constructor(owner: Owner, args: ColorPickerBodySignature['Args']) {
    super(owner, args);
    this.updateInternalState(this.args.value);
    this.recentColors = this.loadRecentColors();
  }

  willDestroy(): void {
    super.willDestroy();
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
  }

  get allowNone(): boolean {
    return this.args.allowNone ?? false;
  }

  syncValue = modifier((_element, [value]: [string]) => {
    if (value !== this.lastSyncedValue) {
      this.updateInternalState(value);
    }
  });

  private updateInternalState(value: string): void {
    this.lastSyncedValue = value;
    const parsed = parse(value);
    if (!parsed) return;
    const hsv = toHsv(parsed);
    if (hsv.h !== undefined && !isNaN(hsv.h)) {
      this.hsvH = hsv.h;
    }
    this.hsvS = hsv.s ?? 0;
    this.hsvV = hsv.v ?? 0;
    this.alpha = hsv.alpha ?? 1;
  }

  /** Builds the OKLCH string from current HSV+alpha state. */
  private currentColorString(): string {
    const oklch = toOklch({
      mode: 'hsv' as const,
      h: this.hsvH,
      s: this.hsvS,
      v: this.hsvV,
      alpha: this.alpha,
    });
    // Keep hue precision (1 decimal) instead of rounding to whole degrees.
    return `oklch(${oklch.l.toFixed(3)} ${oklch.c.toFixed(3)} ${(oklch.h || 0).toFixed(1)} / ${this.alpha.toFixed(2)})`;
  }

  /** Continuous update - emits the new value without touching recents. */
  @action
  private emit(): void {
    const newColorString = this.currentColorString();
    this.lastSyncedValue = newColorString;
    this.args.onUpdate(newColorString);
  }

  /** Commit point (drag end / preset / recent / slider release): emit and
   *  record the result in recent colors. */
  @action
  private commit(): void {
    const newColorString = this.currentColorString();
    this.lastSyncedValue = newColorString;
    this.addToRecentColors(newColorString);
    this.args.onUpdate(newColorString);
  }

  // ── Recent colors ──

  private loadRecentColors(): string[] {
    try {
      const stored = sessionStorage.getItem(RECENT_COLORS_KEY);
      if (stored) {
        return JSON.parse(stored) as string[];
      }
    } catch {
      // ignore
    }
    return [];
  }

  private addToRecentColors(color: string): void {
    const normalized = this.normalizeOklch(color);
    if (!normalized) return;

    const filtered = this.recentColors.filter(
      (c) => this.normalizeOklch(c) !== normalized
    );
    const updated = [color, ...filtered].slice(0, MAX_RECENT_COLORS);
    this.recentColors = updated;

    try {
      sessionStorage.setItem(RECENT_COLORS_KEY, JSON.stringify(updated));
    } catch {
      // ignore
    }
  }

  private normalizeOklch(value: string): string | null {
    const parsed = parse(value);
    if (!parsed) return null;
    return formatRgb(parsed);
  }

  @action
  private onRecentSelect(color: string): void {
    this.updateInternalState(color);
    this.commit();
  }

  /** Live update from the numeric/text inputs. */
  @action
  private onInputsChange(color: string): void {
    this.updateInternalState(color);
    this.emit();
  }

  /** Commit from the numeric/text inputs (blur / Enter). */
  @action
  private onInputsCommit(color: string): void {
    this.updateInternalState(color);
    this.commit();
  }

  @action
  private onGridPointerDown(event: Event): void {
    const e = event as PointerEvent;
    this.gridEl = e.currentTarget as HTMLElement;
    // Route all subsequent pointer events to the grid until release - works
    // for mouse, touch and stylus, and survives the pointer leaving the grid.
    this.gridEl.setPointerCapture(e.pointerId);
    this.isDragging = true;
    this.schedulePointer(e);
    e.preventDefault();
  }

  @action
  private onGridPointerMove(event: Event): void {
    if (!this.isDragging) return;
    const e = event as PointerEvent;
    this.schedulePointer(e);
    e.preventDefault();
  }

  @action
  private onGridPointerUp(event: Event): void {
    if (!this.isDragging) return;
    const e = event as PointerEvent;
    this.isDragging = false;
    this.flushPointer();
    if (this.gridEl?.hasPointerCapture(e.pointerId)) {
      this.gridEl.releasePointerCapture(e.pointerId);
    }
    // Record the final position once, on release.
    this.commit();
  }

  /** Stores the latest pointer position and coalesces emits to one per frame. */
  private schedulePointer(e: PointerEvent): void {
    this.pendingPointer = { clientX: e.clientX, clientY: e.clientY };
    if (this.rafId === null) {
      this.rafId = requestAnimationFrame(() => {
        this.rafId = null;
        this.flushPointer();
      });
    }
  }

  private flushPointer(): void {
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
    const p = this.pendingPointer;
    if (!p) return;
    this.pendingPointer = null;
    const grid = this.gridEl;
    if (!grid) return;
    const rect = grid.getBoundingClientRect();
    if (rect.width === 0 || rect.height === 0) return;
    this.hsvS = clamp01((p.clientX - rect.left) / rect.width);
    this.hsvV = clamp01(1 - (p.clientY - rect.top) / rect.height);
    this.emit();
  }

  @action
  private onHueChange(e: Event): void {
    this.hsvH = parseFloat((e.target as HTMLInputElement).value);
    this.emit();
  }

  @action
  private onAlphaChange(e: Event): void {
    this.alpha = parseFloat((e.target as HTMLInputElement).value);
    this.emit();
  }

  /** Native range inputs fire `change` on release - good moment to record
   *  the result in recent colors. */
  @action
  private onSliderCommit(): void {
    this.commit();
  }

  @action
  private onReset(): void {
    this.args.onReset?.();
  }

  @action
  private onPresetSelect(color: string): void {
    this.updateInternalState(color);
    this.commit();
  }

  @action
  private onPresetNone(): void {
    this.alpha = 0;
    this.commit();
  }

  get rgbValue(): string {
    return formatRgb({
      mode: 'hsv',
      h: this.hsvH,
      s: this.hsvS,
      v: this.hsvV,
      alpha: this.alpha,
    });
  }

  get baseRgbValue(): string {
    return formatRgb({
      mode: 'hsv',
      h: this.hsvH,
      s: this.hsvS,
      v: this.hsvV,
      alpha: 1,
    });
  }

  get canvasBackgroundStyle() {
    const hueColor = formatRgb({ mode: 'hsv', h: this.hsvH, s: 1, v: 1 });
    return htmlSafe(`background-color: ${hueColor};`);
  }

  get canvasHandleStyle() {
    return htmlSafe(
      `left: ${this.hsvS * 100}%; top: ${(1 - this.hsvV) * 100}%; background-color: ${this.baseRgbValue};`
    );
  }

  get hueThumbStyle() {
    const color = formatRgb({ mode: 'hsv', h: this.hsvH, s: 1, v: 1 });
    return htmlSafe(
      `background: linear-gradient(to right, #ff0000 0%, #ffff00 17%, #00ff00 33%, #00ffff 50%, #0000ff 67%, #ff00ff 83%, #ff0000 100%); --thumb-color: ${color};`
    );
  }

  get alphaThumbStyle() {
    return htmlSafe(
      `background: linear-gradient(to right, transparent, ${this.baseRgbValue}); --thumb-color: ${this.rgbValue};`
    );
  }

  get previewStyle() {
    return htmlSafe(`background-color: ${this.rgbValue};`);
  }

  /** Live color string for the numeric inputs - reflects grid/slider drags. */
  get currentValue(): string {
    return this.rgbValue;
  }

  get presetColors(): string[] {
    return PRESET_COLORS;
  }

  get isNoneSelected(): boolean {
    const parsed = parse(this.args.value);
    return (parsed?.alpha ?? 1) === 0;
  }

  isPresetSelected = (color: string): boolean => {
    const parsed1 = parse(color);
    const parsed2 = parse(this.args.value);
    if (!parsed1 || !parsed2) return false;
    return formatRgb(parsed1) === formatRgb(parsed2);
  };

  presetSwatchStyle = (color: string) => {
    return htmlSafe(`background-color: ${color};`);
  };

  /** Class for a color swatch - `selected` toggles the ring. */
  swatchClass = (color: string): string | undefined => {
    return this.isPresetSelected(color)
      ? this.cn.swatchSelected
      : this.cn.swatch;
  };

  /** Class for the "no color" swatch - own checker pattern + selection ring. */
  get noneSwatchClass(): string | undefined {
    return this.isNoneSelected
      ? this.cn.swatchNoneSelected
      : this.cn.swatchNone;
  }

  /** Keyboard control for the saturation/value grid.
   *  Arrows move S/V; Shift = coarse step. */
  @action
  private onGridKeydown(event: Event): void {
    const e = event as KeyboardEvent;
    const fine = e.shiftKey ? 0.1 : 0.02;
    let handled = true;
    switch (e.key) {
      case 'ArrowLeft':
        this.hsvS = clamp01(this.hsvS - fine);
        break;
      case 'ArrowRight':
        this.hsvS = clamp01(this.hsvS + fine);
        break;
      case 'ArrowUp':
        this.hsvV = clamp01(this.hsvV + fine);
        break;
      case 'ArrowDown':
        this.hsvV = clamp01(this.hsvV - fine);
        break;
      default:
        handled = false;
    }
    if (handled) {
      e.preventDefault();
      this.commit();
    }
  }

  get gridValueText(): string {
    return this.intl.t('color.saturationValue', {
      saturation: Math.round(this.hsvS * 100),
      brightness: Math.round(this.hsvV * 100),
    });
  }

  get gridHandleClass(): string | undefined {
    return this.isDragging ? this.cn.gridHandleActive : this.cn.gridHandle;
  }

  <template>
    <div {{this.syncValue @value}} ...attributes>
      <div class={{this.cn.popoverHeader}}>
        <h2 class={{this.cn.headerTitle}}>{{t "color.choose"}}</h2>
        {{#if @onReset}}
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
        {{/if}}
      </div>

      <div
        data-cp-grid="true"
        class={{this.cn.grid}}
        style={{this.canvasBackgroundStyle}}
        role="slider"
        tabindex="0"
        aria-label={{t "color.saturationBrightness"}}
        aria-valuetext={{this.gridValueText}}
        {{on "pointerdown" this.onGridPointerDown}}
        {{on "pointermove" this.onGridPointerMove}}
        {{on "pointerup" this.onGridPointerUp}}
        {{on "pointercancel" this.onGridPointerUp}}
        {{on "keydown" this.onGridKeydown}}
      >
        <div class={{this.gridHandleClass}} style={{this.canvasHandleStyle}} />
      </div>

      <div class={{this.cn.controls}}>
        <div class={{this.cn.sliders}}>
          <div class={{this.cn.sliderContainer}}>
            <input
              data-cp-thumb="true"
              aria-label="Hue"
              type="range"
              min="0"
              max="360"
              value={{this.hsvH}}
              class={{this.cn.sliderInput}}
              style={{this.hueThumbStyle}}
              {{on "input" this.onHueChange}}
              {{on "change" this.onSliderCommit}}
            />
          </div>
          <div class={{this.cn.sliderContainerCheckered}}>
            <input
              data-cp-thumb="true"
              aria-label={{t "color.alpha"}}
              type="range"
              min="0"
              max="1"
              step="0.01"
              value={{this.alpha}}
              class={{this.cn.sliderInput}}
              style={{this.alphaThumbStyle}}
              {{on "input" this.onAlphaChange}}
              {{on "change" this.onSliderCommit}}
            />
          </div>
        </div>
        <div class={{this.cn.previewCheckered}}>
          <div class={{this.cn.previewColor}} style={{this.previewStyle}} />
        </div>
      </div>

      <ColorInputs
        @value={{this.currentValue}}
        @onInput={{this.onInputsChange}}
        @onCommit={{this.onInputsCommit}}
      />

      <div class={{this.cn.presets}}>
        <div class={{this.cn.presetsGrid}}>
          {{#if this.allowNone}}
            <button
              type="button"
              class={{this.noneSwatchClass}}
              aria-label={{t "color.none"}}
              {{on "click" this.onPresetNone}}
            ></button>
          {{/if}}
          {{#each this.presetColors as |color|}}
            <button
              type="button"
              class={{this.swatchClass color}}
              aria-label={{color}}
              style={{this.presetSwatchStyle color}}
              {{on "click" (fn this.onPresetSelect color)}}
            ></button>
          {{/each}}
        </div>
      </div>

      {{#if this.recentColors.length}}
        <div class={{this.cn.recent}}>
          <span class={{this.cn.recentLabel}}>{{t "color.recent"}}</span>
          <div class={{this.cn.presetsGrid}}>
            {{#each this.recentColors as |color|}}
              <button
                type="button"
                class={{this.swatchClass color}}
                aria-label={{color}}
                style={{this.presetSwatchStyle color}}
                {{on "click" (fn this.onRecentSelect color)}}
              ></button>
            {{/each}}
          </div>
        </div>
      {{/if}}
    </div>
  </template>
}
