import { BstIcon } from '@bipboys/basestrom';
import { on } from '@ember/modifier';
import Component from '@glimmer/component';
import { t } from 'ember-intl';

import { cn } from './menu-button.stylex';

export interface MenuButtonSignature {
  Args: {
    /** Whether the menu is open. */
    isOpen?: boolean;
    /** ID of the element controlled by the button (for aria-controls). */
    menuContentId: string;
    /** Callback invoked when toggling the menu. */
    onToggle?: () => void;
  };
  Element: HTMLButtonElement;
}

/**
 * MenuButton - hamburger button for the mobile/tablet header.
 *
 * Hidden on desktop (>= 1024px) through CSS.
 * Switches the icon between the menu and close symbols.
 * Provides aria-controls, aria-expanded, and aria-label attributes.
 */
export default class MenuButton extends Component<MenuButtonSignature> {
  get ariaLabel(): string {
    return this.args.isOpen ? 'menu.close' : 'menu.open';
  }

  handleClick = (): void => {
    this.args.onToggle?.();
  };

  <template>
    <button
      type="button"
      class={{cn.root}}
      aria-controls={{@menuContentId}}
      aria-expanded={{if @isOpen "true" "false"}}
      aria-label={{t this.ariaLabel}}
      {{on "click" this.handleClick}}
      ...attributes
    >
      <span class={{cn.label}}>{{t "menu.label"}}</span>

      {{#if @isOpen}}
        {{! Close (X) icon }}
        <BstIcon @size="16px" class={{cn.icon}}>
          <path
            d="M18 6 6 18M6 6l12 12"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            fill="none"
          />
        </BstIcon>
      {{else}}
        {{! Hamburger (menu) icon }}
        <BstIcon @size="16px" class={{cn.icon}}>
          <path
            d="M3 12h18M3 6h18M3 18h18"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            fill="none"
          />
        </BstIcon>
      {{/if}}
    </button>
  </template>
}
