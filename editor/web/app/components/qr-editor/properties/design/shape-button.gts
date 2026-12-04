import { on } from '@ember/modifier/on';
import Component from '@glimmer/component';
import type { ComponentLike } from '@glint/template';
import { classFor, type ShapeButtonSize } from './shape-button.stylex';

/**
 * ShapeButton - single, presentational design button shared by the finder
 * pattern and module shape rows. It knows nothing about the qr-editor
 * service: the parent passes in a glyph component, an aria label, the
 * selected state and a click handler.
 *
 * Usage:
 *
 * ```hbs
 * <ShapeButton
 *   @icon={{this.iconFor module}}
 *   @label={{this.labelFor module}}
 *   @selected={{eq this.currentModule module}}
 *   @onClick={{fn this.selectModule module}}
 *   @size={{32}}
 * />
 * ```
 *
 * The icon component must accept an `@size={{number}}` argument and render
 * an SVG. Both `MODULE_SHAPE_ICON_COMPONENTS[i]` and
 * `FINDER_SHAPE_ICON_COMPONENTS[i]` follow that contract.
 */

export type ShapeIconComponent = ComponentLike<{
  Args: { size?: number };
  Element: SVGElement;
}>;

export interface ShapeButtonSignature {
  Args: {
    /** Icon glyph rendered inside the button. */
    icon: ShapeIconComponent;
    /** Accessible label and tooltip text. */
    label: string;
    /** Selected state - adds an active ring and accent color. */
    selected?: boolean;
    /** Disabled state. */
    disabled?: boolean;
    /** Click handler. */
    onClick?: () => void;
    /** Hit area size in pixels. Defaults to 32. */
    size?: ShapeButtonSize;
  };
  Element: HTMLButtonElement;
}

export default class ShapeButton extends Component<ShapeButtonSignature> {
  get size(): ShapeButtonSize {
    return this.args.size ?? 32;
  }

  get rootClass(): string | undefined {
    return classFor(this.size, !!this.args.selected);
  }

  get iconSize(): number {
    return this.size;
  }

  handleClick = (): void => {
    if (!this.args.disabled) {
      this.args.onClick?.();
    }
  };

  <template>
    <button
      type="button"
      class={{this.rootClass}}
      aria-label={{@label}}
      aria-pressed={{if @selected "true" "false"}}
      title={{@label}}
      disabled={{@disabled}}
      ...attributes
      {{on "click" this.handleClick}}
    >
      {{#let @icon as |IconComponent|}}
        <IconComponent @size={{this.iconSize}} />
      {{/let}}
    </button>
  </template>
}
