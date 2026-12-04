import {
  BstHeadingXSmall,
  BstIconHide,
  BstParagraphMedium,
} from '@bipboys/basestrom';
import Component from '@glimmer/component';
import type { ComponentLike } from '@glint/template';
import { cn, o } from './index.stylex';

/**
 * EmptyState - local placeholder block for "no data" / "all caught up" scenes.
 *
 * Inspired by baseweb's centered column pattern: icon, title, message, and
 * an action area. All slots are optional, but at least one of `@title` /
 * `@message` should be supplied.
 *
 * Usage:
 * ```hbs
 * {{! Default icon (BstIconHide) }}
 * <EmptyState @title="All caught up" @message="There are no new messages." />
 *
 * {{! Custom icon via @icon argument }}
 * <EmptyState @title="Error" @icon={{BstIconAlert}} />
 *
 * {{! Custom icon via block (takes priority over @icon) }}
 * <EmptyState @title="Folder is empty">
 *   <:icon>
 *     <BstIconSearch @size="64px" />
 *   </:icon>
 * </EmptyState>
 * ```
 */
export interface EmptyStateSignature {
  Args: {
    /** Bold title above the message. */
    title?: string;
    /** Supporting message text. */
    message?: string;
    /** Icon glyph size when the default icon is used. Default: `64px`. */
    iconSize?: string;
    /** Icon component to render instead of the default BstIconHide. Ignored if <:icon> block is provided. */
    icon?: ComponentLike<{ Args: { size?: string }; Element: SVGSVGElement }>;
  };
  Blocks: {
    /** Replace the default `<BstIconHide>` glyph (highest priority). */
    icon: [];
    /** Trailing actions (e.g. a `<BstButton>`). */
    action: [];
    /** Default block - appended after the message; intended for richer content. */
    default: [];
  };
  Element: HTMLDivElement;
}

export default class EmptyState extends Component<EmptyStateSignature> {
  cn = cn;
  o = o;

  get iconSize(): string {
    return this.args.iconSize ?? '64px';
  }

  <template>
    <div class={{this.cn.root}} ...attributes>
      <div class={{this.cn.iconSlot}}>
        {{#if (has-block "icon")}}
          {{yield to="icon"}}
        {{else if @icon}}
          <@icon @size={{this.iconSize}} />
        {{else}}
          <BstIconHide @size={{this.iconSize}} />
        {{/if}}
      </div>

      {{#if @title}}
        <BstHeadingXSmall @overrides={{this.o.title}}>
          {{@title}}
        </BstHeadingXSmall>
      {{/if}}

      {{#if @message}}
        <BstParagraphMedium @overrides={{this.o.message}}>
          {{@message}}
        </BstParagraphMedium>
      {{/if}}

      {{#if (has-block "default")}}
        {{yield}}
      {{/if}}

      {{#if (has-block "action")}}
        <div class={{this.cn.actionSlot}}>
          {{yield to="action"}}
        </div>
      {{/if}}
    </div>
  </template>
}

declare module '@glint/ember-tsc/types' {
  export default interface Registry {
    EmptyState: typeof EmptyState;
  }
}
