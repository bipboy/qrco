import { on } from '@ember/modifier/on';
import { action } from '@ember/object';
import type Owner from '@ember/owner';
import didInsert from '@ember/render-modifiers/modifiers/did-insert';
import { htmlSafe } from '@ember/template';
import {
  autoUpdate,
  computePosition,
  flip,
  offset,
  shift,
  size,
} from '@floating-ui/dom';
import Component from '@glimmer/component';
import { t } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import { formatRgb, parse } from 'culori';
import { modifier } from 'ember-modifier';
import ColorPickerBody from './body.gts';
import { cn } from './index.stylex';
import './popover.css';
import popoverModal from './primitives/popover-modal';
import { cn as theme } from './theme.stylex';

const getBodyElement = (): Element => document.body;

interface OklchColorPickerSignature {
  Args: {
    label?: string;
    value: string;
    onUpdate: (value: string) => void;
    onReset?: () => void;
    disabled?: boolean;
    /** Show the "no color" (transparent) swatch in the body. */
    allowNone?: boolean;
  };
  Element: HTMLButtonElement;
}

export default class OklchColorPickerComponent extends Component<OklchColorPickerSignature> {
  cn = cn;
  theme = theme;

  @tracked isOpen = false;

  private pickerElement?: HTMLDivElement;
  private buttonElement?: HTMLButtonElement;

  constructor(owner: Owner, args: OklchColorPickerSignature['Args']) {
    super(owner, args);
  }

  anchorPositioning = modifier((element: HTMLElement) => {
    this.pickerElement = element as HTMLDivElement;
    if (!this.buttonElement || !this.pickerElement) return;

    let cancelled = false;
    const cleanup = autoUpdate(this.buttonElement, this.pickerElement, () => {
      if (!this.buttonElement || !this.pickerElement) return;
      computePosition(this.buttonElement, this.pickerElement, {
        strategy: 'fixed',
        placement: 'bottom-end',
        middleware: [
          offset(8),
          flip(),
          shift({ padding: 10 }),
          // Constrain the popover to the space that's actually available so
          // it never spills off small / mobile viewports. The body becomes
          // scrollable (overflow-y: auto in index.stylex) when content is
          // taller than the room we have.
          size({
            padding: 10,
            apply({ availableWidth, availableHeight, elements }) {
              Object.assign(elements.floating.style, {
                maxWidth: `${Math.max(0, availableWidth)}px`,
                maxHeight: `${Math.max(0, availableHeight)}px`,
              });
            },
          }),
        ],
      }).then(({ x, y }) => {
        if (cancelled || !this.pickerElement) return;
        Object.assign(this.pickerElement.style, {
          left: `${x}px`,
          top: `${y}px`,
        });
      });
    });
    return () => {
      cancelled = true;
      cleanup();
    };
  });

  @action
  private onToggle(): void {
    if (this.args.disabled) return;
    this.isOpen = !this.isOpen;
  }

  @action
  private onClose(): void {
    this.isOpen = false;
  }

  @action
  private onReset(): void {
    this.args.onReset?.();
    this.isOpen = false;
  }

  @action
  private registerAnchor(element: HTMLButtonElement): void {
    this.buttonElement = element;
  }

  get anchorButtonStyle() {
    const parsed = parse(this.args.value);
    if (!parsed) return htmlSafe('background-color: transparent;');
    return htmlSafe(`background-color: ${formatRgb(parsed)};`);
  }

  get bgLargeStyle() {
    return htmlSafe(
      'background-image: conic-gradient(from 90deg at 50% 50%, #d9d9d9 25%, #fff 0, #fff 50%, #d9d9d9 0, #d9d9d9 75%, #fff 0); background-size: 10px 10px;'
    );
  }

  get anchorClass(): string | undefined {
    return this.args.disabled ? this.cn.anchorDisabled : this.cn.anchor;
  }

  get labelClass(): string | undefined {
    return this.args.disabled ? this.cn.labelDisabled : this.cn.label;
  }

  <template>
    <div class="{{this.anchorClass}} {{this.theme.themeBridge}}">
      <div class={{this.cn.anchorButton}}>
        <button
          ...attributes
          class={{this.cn.triggerButton}}
          type="button"
          disabled={{@disabled}}
          {{on "click" this.onToggle}}
          {{didInsert this.registerAnchor}}
        >
          <div class={{this.cn.swatchWrap}}>
            <div class={{this.cn.swatchSurface}} style={{this.bgLargeStyle}} />
          </div>
          <div class={{this.cn.swatchWrap}}>
            <div
              class={{this.cn.swatchSurface}}
              style={{this.anchorButtonStyle}}
            />
          </div>
        </button>
      </div>
      {{#if @label}}
        <span class={{this.labelClass}}>{{@label}}</span>
      {{/if}}
    </div>

    {{#if this.isOpen}}
      {{#in-element (getBodyElement) insertBefore=null}}
        <div
          data-cp-backdrop="true"
          class={{this.cn.backdrop}}
          {{on "click" this.onToggle}}
        />
        <div
          data-cp-popover="true"
          class="{{this.cn.popover}} {{this.theme.themeBridge}}"
          role="dialog"
          aria-modal="true"
          aria-label={{t "color.choose"}}
          tabindex="-1"
          {{this.anchorPositioning}}
          {{popoverModal onClose=this.onClose}}
        >
          <ColorPickerBody
            @value={{@value}}
            @onUpdate={{@onUpdate}}
            @onReset={{if @onReset this.onReset}}
            @allowNone={{@allowNone}}
          />
        </div>
      {{/in-element}}
    {{/if}}
  </template>
}
