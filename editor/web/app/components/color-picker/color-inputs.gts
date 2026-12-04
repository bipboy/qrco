import { fn, get } from '@ember/helper';
import { on } from '@ember/modifier/on';
import { action } from '@ember/object';
import type Owner from '@ember/owner';
import Component from '@glimmer/component';
import { t } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import { converter, formatHex, formatHex8, formatRgb, parse } from 'culori';
import { modifier } from 'ember-modifier';
import { eq } from 'ember-truth-helpers';
import { cn } from './color-inputs.stylex';
import CpIcon from './primitives/icon.gts';

/**
 * Numeric / text color inputs - HEX, RGB, HSL, HSB and OKLCH, each with an
 * alpha field, plus copy-to-clipboard.
 *
 * Self-contained and reusable: it takes a parseable color string and emits a
 * parseable color string. The host normalizes through whatever internal model
 * it likes (here: the picker body's HSV+alpha state).
 *
 * Editing model: per-channel text drafts. Drafts re-sync from `@value` on
 * every external change except the field currently focused, so live updates
 * from the grid/sliders are reflected without clobbering what the user types.
 */

type Format = 'hex' | 'rgb' | 'hsl' | 'hsb' | 'oklch';

interface ChannelDef {
  key: string;
  label: string;
  wide?: boolean;
  kind: 'int' | 'float' | 'hex';
  min?: number;
  max?: number;
}

const ALPHA_CHANNEL: ChannelDef = {
  key: 'a',
  label: 'A',
  kind: 'int',
  min: 0,
  max: 100,
};

const CHANNELS: Record<Format, ChannelDef[]> = {
  hex: [{ key: 'hex', label: 'HEX', wide: true, kind: 'hex' }, ALPHA_CHANNEL],
  rgb: [
    { key: 'r', label: 'R', kind: 'int', min: 0, max: 255 },
    { key: 'g', label: 'G', kind: 'int', min: 0, max: 255 },
    { key: 'b', label: 'B', kind: 'int', min: 0, max: 255 },
    ALPHA_CHANNEL,
  ],
  hsl: [
    { key: 'h', label: 'H', kind: 'int', min: 0, max: 360 },
    { key: 's', label: 'S', kind: 'int', min: 0, max: 100 },
    { key: 'l', label: 'L', kind: 'int', min: 0, max: 100 },
    ALPHA_CHANNEL,
  ],
  hsb: [
    { key: 'h', label: 'H', kind: 'int', min: 0, max: 360 },
    { key: 's', label: 'S', kind: 'int', min: 0, max: 100 },
    { key: 'b', label: 'B', kind: 'int', min: 0, max: 100 },
    ALPHA_CHANNEL,
  ],
  oklch: [
    { key: 'l', label: 'L', kind: 'int', min: 0, max: 100 },
    { key: 'c', label: 'C', kind: 'float', min: 0, max: 0.5 },
    { key: 'h', label: 'H', kind: 'int', min: 0, max: 360 },
    ALPHA_CHANNEL,
  ],
};

const FORMATS: { value: Format; label: string }[] = [
  { value: 'hex', label: 'HEX' },
  { value: 'rgb', label: 'RGB' },
  { value: 'hsl', label: 'HSL' },
  { value: 'hsb', label: 'HSB' },
  { value: 'oklch', label: 'OKLCH' },
];

const HEX_RE = /^#?([0-9a-fA-F]{3}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$/;

const toRgb = converter('rgb');
const toHsl = converter('hsl');
const toHsv = converter('hsv');
const toOklch = converter('oklch');

const round = (n: number): number => Math.round(n);

export interface ColorInputsSignature {
  Args: {
    /** Current color as any parseable CSS string. */
    value: string;
    /** Live update while typing a valid value. */
    onInput: (value: string) => void;
    /** Commit point (blur / Enter). */
    onCommit: (value: string) => void;
  };
  Element: HTMLDivElement;
}

export default class ColorInputs extends Component<ColorInputsSignature> {
  cn = cn;

  @tracked format: Format = 'hex';
  @tracked drafts: Record<string, string> = {};
  @tracked invalidKeys: string[] = [];
  @tracked copied = false;

  private focusedKey: string | null = null;
  private lastValueSeen = '';
  private copyTimer: number | null = null;

  constructor(owner: Owner, args: ColorInputsSignature['Args']) {
    super(owner, args);
    this.syncDrafts(this.args.value);
  }

  willDestroy(): void {
    super.willDestroy();
    if (this.copyTimer !== null) {
      clearTimeout(this.copyTimer);
    }
  }

  /** Re-sync drafts when the external value changes (skipping any field the
   *  user is actively editing). */
  watchValue = modifier((_el, [value]: [string]) => {
    if (value !== this.lastValueSeen) {
      this.syncDrafts(value);
    }
  });

  get channels(): ChannelDef[] {
    return CHANNELS[this.format];
  }

  get formatOptions() {
    return FORMATS;
  }

  // ── Derivation: color string → channel display values ──

  private channelValues(value: string, format: Format): Record<string, string> {
    const parsed = parse(value);
    if (!parsed) return {};
    const alpha = round((parsed.alpha ?? 1) * 100).toString();

    switch (format) {
      case 'hex': {
        const hex = (formatHex(parsed) ?? '#000000').toUpperCase();
        return { hex, a: alpha };
      }
      case 'rgb': {
        const c = toRgb(parsed);
        return {
          r: round((c.r ?? 0) * 255).toString(),
          g: round((c.g ?? 0) * 255).toString(),
          b: round((c.b ?? 0) * 255).toString(),
          a: alpha,
        };
      }
      case 'hsl': {
        const c = toHsl(parsed);
        return {
          h: round(c.h ?? 0).toString(),
          s: round((c.s ?? 0) * 100).toString(),
          l: round((c.l ?? 0) * 100).toString(),
          a: alpha,
        };
      }
      case 'hsb': {
        const c = toHsv(parsed);
        return {
          h: round(c.h ?? 0).toString(),
          s: round((c.s ?? 0) * 100).toString(),
          b: round((c.v ?? 0) * 100).toString(),
          a: alpha,
        };
      }
      case 'oklch': {
        const c = toOklch(parsed);
        return {
          l: round((c.l ?? 0) * 100).toString(),
          c: (c.c ?? 0).toFixed(3),
          h: round(c.h ?? 0).toString(),
          a: alpha,
        };
      }
    }
  }

  private syncDrafts(value: string): void {
    this.lastValueSeen = value;
    const next = this.channelValues(value, this.format);
    if (this.focusedKey && this.drafts[this.focusedKey] !== undefined) {
      // Preserve the field being typed in.
      next[this.focusedKey] = this.drafts[this.focusedKey] as string;
    }
    this.drafts = next;
    this.invalidKeys = [];
  }

  // ── Validation + building a color string from drafts ──

  private validate(def: ChannelDef, raw: string): number | string | null {
    const v = raw.trim();
    if (def.kind === 'hex') {
      return HEX_RE.test(v) ? (v.startsWith('#') ? v : `#${v}`) : null;
    }
    if (v === '') return null;
    const num = Number(v);
    if (Number.isNaN(num)) return null;
    const min = def.min ?? -Infinity;
    const max = def.max ?? Infinity;
    if (num < min || num > max) return null;
    return def.kind === 'int' ? round(num) : num;
  }

  /** Validates every channel of the current format; returns parsed values or
   *  null if any field is invalid (and records the offenders). */
  private parseDrafts(): Record<string, number | string> | null {
    const out: Record<string, number | string> = {};
    const invalid: string[] = [];
    for (const def of this.channels) {
      const parsed = this.validate(def, this.drafts[def.key] ?? '');
      if (parsed === null) {
        invalid.push(def.key);
      } else {
        out[def.key] = parsed;
      }
    }
    this.invalidKeys = invalid;
    return invalid.length === 0 ? out : null;
  }

  /** Builds a parseable CSS string from validated channel values. */
  private buildColor(vals: Record<string, number | string>): string | null {
    const a = (vals['a'] as number) / 100;
    switch (this.format) {
      case 'hex': {
        const parsed = parse(vals['hex'] as string);
        if (!parsed) return null;
        return formatRgb({ ...parsed, alpha: a });
      }
      case 'rgb':
        return `rgb(${vals['r']} ${vals['g']} ${vals['b']} / ${a})`;
      case 'hsl':
        return `hsl(${vals['h']} ${vals['s']}% ${vals['l']}% / ${a})`;
      case 'hsb':
        return formatRgb({
          mode: 'hsv',
          h: vals['h'] as number,
          s: (vals['s'] as number) / 100,
          v: (vals['b'] as number) / 100,
          alpha: a,
        });
      case 'oklch':
        return `oklch(${(vals['l'] as number) / 100} ${vals['c']} ${vals['h']} / ${a})`;
    }
  }

  // ── Events ──

  @action
  onFormatChange(event: Event): void {
    const next = (event.target as HTMLSelectElement).value as Format;
    this.format = next;
    this.focusedKey = null;
    // Repopulate drafts for the new format from the current value.
    this.syncDrafts(this.args.value);
  }

  @action
  onFocus(key: string): void {
    this.focusedKey = key;
  }

  @action
  onInput(key: string, event: Event): void {
    const value = (event.target as HTMLInputElement).value;
    this.drafts = { ...this.drafts, [key]: value };
    const vals = this.parseDrafts();
    if (!vals) return;
    const color = this.buildColor(vals);
    if (color) this.args.onInput(color);
  }

  @action
  onBlur(): void {
    this.focusedKey = null;
    const vals = this.parseDrafts();
    if (vals) {
      const color = this.buildColor(vals);
      if (color) this.args.onCommit(color);
    }
    // Normalize the displayed drafts back from the canonical value.
    this.syncDrafts(this.args.value);
  }

  @action
  onKeydown(event: Event): void {
    if ((event as KeyboardEvent).key === 'Enter') {
      (event.target as HTMLInputElement).blur();
    }
  }

  /** Canonical CSS string for the current format, used for copy. */
  private formatString(): string {
    const vals = this.channelValues(this.args.value, this.format);
    const a = Number(vals['a'] ?? '100');
    switch (this.format) {
      case 'hex': {
        if (a < 100) {
          const parsed = parse(this.args.value);
          return parsed ? (formatHex8(parsed) ?? vals['hex'] ?? '') : '';
        }
        return vals['hex'] ?? '';
      }
      case 'rgb':
        return a < 100
          ? `rgb(${vals['r']} ${vals['g']} ${vals['b']} / ${a}%)`
          : `rgb(${vals['r']} ${vals['g']} ${vals['b']})`;
      case 'hsl':
        return a < 100
          ? `hsl(${vals['h']} ${vals['s']}% ${vals['l']}% / ${a}%)`
          : `hsl(${vals['h']} ${vals['s']}% ${vals['l']}%)`;
      case 'hsb':
        return `hsb(${vals['h']} ${vals['s']}% ${vals['b']}%)`;
      case 'oklch':
        return a < 100
          ? `oklch(${vals['l']}% ${vals['c']} ${vals['h']} / ${a}%)`
          : `oklch(${vals['l']}% ${vals['c']} ${vals['h']})`;
    }
  }

  @action
  async onCopy(): Promise<void> {
    const text = this.formatString();
    try {
      await navigator.clipboard.writeText(text);
      this.copied = true;
      if (this.copyTimer !== null) clearTimeout(this.copyTimer);
      this.copyTimer = window.setTimeout(() => {
        this.copied = false;
        this.copyTimer = null;
      }, 1200);
    } catch {
      // Clipboard may be unavailable (insecure context); fail silently.
    }
  }

  inputClass = (key: string): string | undefined => {
    return this.invalidKeys.includes(key)
      ? this.cn.inputInvalid
      : this.cn.input;
  };

  get copyClass(): string | undefined {
    return this.copied ? this.cn.copyButtonDone : this.cn.copyButton;
  }

  fieldClass = (wide: boolean | undefined): string | undefined => {
    return wide ? this.cn.fieldWide : this.cn.field;
  };

  <template>
    <div class={{this.cn.root}} {{this.watchValue @value}} ...attributes>
      <div class={{this.cn.row}}>
        <select
          class={{this.cn.formatSelect}}
          aria-label={{t "color.format"}}
          {{on "change" this.onFormatChange}}
        >
          {{#each this.formatOptions as |fmt|}}
            <option value={{fmt.value}} selected={{eq fmt.value this.format}}>
              {{fmt.label}}
            </option>
          {{/each}}
        </select>

        <div class={{this.cn.fields}}>
          {{#each this.channels as |ch|}}
            <div class={{this.fieldClass ch.wide}}>
              <input
                type="text"
                class={{this.inputClass ch.key}}
                value={{get this.drafts ch.key}}
                aria-label={{ch.label}}
                inputmode={{if (eq ch.kind "hex") "text" "decimal"}}
                spellcheck="false"
                autocomplete="off"
                {{on "focus" (fn this.onFocus ch.key)}}
                {{on "input" (fn this.onInput ch.key)}}
                {{on "blur" this.onBlur}}
                {{on "keydown" this.onKeydown}}
              />
              <span class={{this.cn.fieldLabel}}>{{ch.label}}</span>
            </div>
          {{/each}}
        </div>

        <button
          type="button"
          class={{this.copyClass}}
          aria-label={{t "color.copy"}}
          {{on "click" this.onCopy}}
        >
          {{#if this.copied}}
            <CpIcon @size="14px">
              <path
                d="M20 6L9 17l-5-5"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                fill="none"
              />
            </CpIcon>
          {{else}}
            <CpIcon @size="14px">
              <path
                d="M9 9h10v10H9zM5 15V5h10"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                fill="none"
              />
            </CpIcon>
          {{/if}}
        </button>
      </div>
    </div>
  </template>
}
