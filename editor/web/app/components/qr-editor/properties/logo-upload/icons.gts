import { BstIcon } from '@bipboys/basestrom';
import templateOnlyComponent from '@ember/component/template-only';

/**
 * Local 24×24 glyph for the logo-upload action button. Wraps `BstIcon` so
 * size/color args stay consistent with the rest of basestrom iconography.
 */

interface GlyphSig {
  Args: {
    size?: string;
    color?: string;
    title?: string;
  };
  Element: SVGSVGElement;
}

/* eslint-disable max-len */

export const IconUpload = <template>
  <BstIcon @size={{@size}} @color={{@color}} @title={{@title}} ...attributes>
    <path
      d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      fill="none"
    />
    <path
      d="M17 8l-5-5-5 5M12 3v12"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      fill="none"
    />
  </BstIcon>
</template> satisfies TemplateOnlyComponent<GlyphSig>;

/* eslint-enable max-len */

type TemplateOnlyComponent<S> = ReturnType<typeof templateOnlyComponent<S>>;
