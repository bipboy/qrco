import type { TOC } from '@ember/component/template-only';

/**
 * Inline SVG icon wrapper - replaces basestrom's `BstIcon`.
 *
 * Children are raw SVG path/shape elements drawn on a 24×24 viewBox (the same
 * coordinate space the picker's paths already used). Size defaults to 1em so
 * the icon inherits the button's font size; pass `@size` to override.
 *
 * Usage:
 *   <CpIcon @size="14px">
 *     <path d="…" stroke="currentColor" … />
 *   </CpIcon>
 */
interface CpIconSignature {
  Args: {
    size?: string;
  };
  Blocks: {
    default: [];
  };
  Element: SVGSVGElement;
}

const CpIcon: TOC<CpIconSignature> = <template>
  <svg
    width={{if @size @size "1em"}}
    height={{if @size @size "1em"}}
    viewBox="0 0 24 24"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    aria-hidden="true"
    focusable="false"
    ...attributes
  >
    {{yield}}
  </svg>
</template>;

export default CpIcon;
