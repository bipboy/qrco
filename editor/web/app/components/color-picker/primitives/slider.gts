import { on } from '@ember/modifier/on';
import { action } from '@ember/object';
import { htmlSafe } from '@ember/template';
import Component from '@glimmer/component';
import './slider.css';
import { cn } from './slider.stylex';

/**
 * Plain range slider - replaces basestrom's `BstSlider` for the gradient angle
 * and radial-ratio controls.
 *
 * Wraps a native `<input type="range">` (keyboard-accessible for free) and
 * paints a filled accent track via the `--cp-range-fill` custom property.
 * Emits the parsed numeric value through `@onChange`.
 */
interface CpSliderSignature {
  Args: {
    value: number;
    min: number;
    max: number;
    step?: number;
    label?: string;
    /** Rendered next to the label, e.g. "45°" or "100%". */
    displayValue?: string;
    ariaLabel?: string;
    onChange: (value: number) => void;
  };
  Element: HTMLDivElement;
}

export default class CpSlider extends Component<CpSliderSignature> {
  cn = cn;

  get step(): number {
    return this.args.step ?? 1;
  }

  get fillStyle() {
    const { value, min, max } = this.args;
    const span = max - min || 1;
    const pct = Math.max(0, Math.min(100, ((value - min) / span) * 100));
    return htmlSafe(`--cp-range-fill: ${pct}%;`);
  }

  @action
  onInput(event: Event): void {
    const next = parseFloat((event.target as HTMLInputElement).value);
    if (!Number.isNaN(next)) {
      this.args.onChange(next);
    }
  }

  <template>
    <div class={{this.cn.root}} ...attributes>
      {{#if @label}}
        <div class={{this.cn.header}}>
          <span class={{this.cn.label}}>{{@label}}</span>
          {{#if @displayValue}}
            <span class={{this.cn.value}}>{{@displayValue}}</span>
          {{/if}}
        </div>
      {{/if}}
      <input
        data-cp-range="true"
        type="range"
        class={{this.cn.input}}
        min={{@min}}
        max={{@max}}
        step={{this.step}}
        value={{@value}}
        aria-label={{@ariaLabel}}
        style={{this.fillStyle}}
        {{on "input" this.onInput}}
      />
    </div>
  </template>
}
