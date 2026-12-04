import type { TOC } from '@ember/component/template-only';
import { fn } from '@ember/helper';
import { on } from '@ember/modifier/on';
import { eq } from 'ember-truth-helpers';
import { cn } from './primitives.stylex';

/**
 * Segmented control - replaces basestrom's `BstButtonGroup` (mode tabs) and the
 * linear/radial `BstRadioGroup`.
 *
 * Generic over the option value type. Renders a radiogroup of mutually
 * exclusive buttons; the active option carries `aria-checked`.
 *
 *   <CpSegmented
 *     @options={{this.modeOptions}}
 *     @value={{this.mode}}
 *     @onChange={{this.handleModeChange}}
 *     @ariaLabel="Fill mode"
 *   />
 */
export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
}

interface CpSegmentedSignature<T extends string> {
  Args: {
    options: ReadonlyArray<SegmentedOption<T>>;
    value: T;
    onChange: (value: T) => void;
    ariaLabel?: string;
  };
  Element: HTMLDivElement;
}

const CpSegmented: TOC<CpSegmentedSignature<string>> = <template>
  <div
    class={{cn.segmented}}
    role="radiogroup"
    aria-label={{@ariaLabel}}
    ...attributes
  >
    {{#each @options as |option|}}
      <button
        type="button"
        role="radio"
        aria-checked={{if (eq option.value @value) "true" "false"}}
        class={{if (eq option.value @value) cn.segmentActive cn.segment}}
        {{on "click" (fn @onChange option.value)}}
      >
        {{option.label}}
      </button>
    {{/each}}
  </div>
</template>;

export default CpSegmented;
