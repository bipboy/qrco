import type { TOC } from '@ember/component/template-only';
import { cn } from './primitives.stylex';

/**
 * Square icon button - replaces basestrom's `BstButton @shape="square"`.
 *
 * Styling comes from the picker's own `--cp-*` tokens (no host design system).
 * Pass `aria-label` via `...attributes`; the click handler is wired by the
 * caller with `{{on "click" …}}` likewise through `...attributes`.
 */
interface CpIconButtonSignature {
  Args: {
    disabled?: boolean;
  };
  Blocks: {
    default: [];
  };
  Element: HTMLButtonElement;
}

const CpIconButton: TOC<CpIconButtonSignature> = <template>
  <button
    type="button"
    class={{cn.iconButton}}
    disabled={{@disabled}}
    ...attributes
  >
    {{yield}}
  </button>
</template>;

export default CpIconButton;
