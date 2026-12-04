/**
 * Interactive - a polymorphic interactive element.
 *
 * Renders <button>, <a>, or <LinkTo> depending on the provided arguments.
 * The HDS Interactive pattern uses one wrapper to select the HTML element,
 * while visual styling is provided externally through the class attribute.
 *
 * Usage:
 * ```gts
 * <Interactive class="my-btn">Click me</Interactive>          → <button>
 * <Interactive @href="https://..." class="my-btn">Link</Interactive> → <a>
 * <Interactive @route="app.codes" class="my-btn">Go</Interactive>     → <LinkTo>
 * ```
 */
import { on } from '@ember/modifier';
import { LinkTo } from '@ember/routing';
import Component from '@glimmer/component';

export interface InteractiveSignature {
  Args: {
    /** External URL - renders <a> */
    href?: string;
    /** Open in new tab (default: true when href is set) */
    isHrefExternal?: boolean;
    /** Ember route name - renders <LinkTo> */
    route?: string;
    /** Route model(s) */
    models?: unknown[];
    model?: unknown;
    /** Query params for LinkTo */
    query?: Record<string, unknown>;
    /** @current-when for LinkTo */
    'current-when'?: string | boolean;
    replace?: boolean;
    /** If true, button is disabled */
    disabled?: boolean;
  };
  Blocks: {
    default: [];
  };
  Element: HTMLAnchorElement | HTMLButtonElement;
}

export default class Interactive extends Component<InteractiveSignature> {
  get isHrefExternal(): boolean {
    return this.args.isHrefExternal ?? true;
  }

  get query(): Record<string, unknown> {
    return this.args.query ?? {};
  }

  /**
   * Forward Space as a click for <a> elements
   * (by default, <a> responds only to Enter).
   */
  onKeyUp = (event: KeyboardEvent): void => {
    if (event.key === ' ' || event.code === 'Space') {
      (event.target as HTMLElement).click();
    }
  };

  <template>
    {{~#if @route~}}
      {{~#if @models~}}
        <LinkTo
          @route={{@route}}
          @models={{@models}}
          @query={{this.query}}
          @current-when={{@current-when}}
          @replace={{@replace}}
          ...attributes
        >{{yield}}</LinkTo>
      {{~else if @model~}}
        <LinkTo
          @route={{@route}}
          @model={{@model}}
          @query={{this.query}}
          @current-when={{@current-when}}
          @replace={{@replace}}
          ...attributes
        >{{yield}}</LinkTo>
      {{~else~}}
        <LinkTo
          @route={{@route}}
          @query={{this.query}}
          @current-when={{@current-when}}
          @replace={{@replace}}
          ...attributes
        >{{yield}}</LinkTo>
      {{~/if~}}
    {{~else if @href~}}
      {{~#if this.isHrefExternal~}}
        <a
          target="_blank"
          rel="noopener noreferrer"
          ...attributes
          href={{@href}}
          {{on "keyup" this.onKeyUp}}
        >{{yield}}</a>
      {{~else~}}
        <a
          ...attributes
          href={{@href}}
          {{on "keyup" this.onKeyUp}}
        >{{yield}}</a>
      {{~/if~}}
    {{~else~}}
      <button
        type="button"
        disabled={{@disabled}}
        ...attributes
      >{{yield}}</button>
    {{~/if~}}
  </template>
}
