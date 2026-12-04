import { BstIcon } from '@bipboys/basestrom';
import templateOnlyComponent from '@ember/component/template-only';

/**
 * Local 24×24 glyphs for the docker bar. Each one is a thin wrapper around
 * `BstIcon` so we keep the basestrom sizing/color contract while not pulling
 * in HDS. Stroke-based, follow `currentColor`.
 *
 * One template-only component per icon. Use as:
 * ```hbs
 * <IconEdit @size="20px" />
 * ```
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

export const IconEdit = <template>
  <BstIcon @size={{@size}} @color={{@color}} @title={{@title}} ...attributes>
    <path
      d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      fill="none"
    />
    <path
      d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      fill="none"
    />
  </BstIcon>
</template> satisfies TemplateOnlyComponent<GlyphSig>;

export const IconSettings = <template>
  <BstIcon @size={{@size}} @color={{@color}} @title={{@title}} ...attributes>
    <circle
      cx="12"
      cy="12"
      r="3"
      stroke="currentColor"
      stroke-width="2"
      fill="none"
    />
    <path
      d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      fill="none"
    />
  </BstIcon>
</template> satisfies TemplateOnlyComponent<GlyphSig>;

export const IconReset = <template>
  <BstIcon @size={{@size}} @color={{@color}} @title={{@title}} ...attributes>
    <path
      d="M3 12a9 9 0 1 0 3-6.7L3 8"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      fill="none"
    />
    <path
      d="M3 3v5h5"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      fill="none"
    />
  </BstIcon>
</template> satisfies TemplateOnlyComponent<GlyphSig>;

export const IconWand = <template>
  <BstIcon @size={{@size}} @color={{@color}} @title={{@title}} ...attributes>
    <path
      d="M15 4V2M15 16v-2M8 9h2M20 9h2M17.8 11.8l1.4 1.4M17.8 6.2l1.4-1.4"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      fill="none"
    />
    <path
      d="M3 21l9-9M12.5 8.5l3 3"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      fill="none"
    />
  </BstIcon>
</template> satisfies TemplateOnlyComponent<GlyphSig>;

/* eslint-enable max-len */

// Older versions of @glint don't ship TemplateOnlyComponent in the public
// signature, so we fake the type to make `satisfies` happy. (No runtime cost.)
type TemplateOnlyComponent<S> = ReturnType<typeof templateOnlyComponent<S>>;
