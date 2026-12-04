import type { TOC } from '@ember/component/template-only';
import { cn } from './index.stylex';

/**
 * AppShell - flex column layout host (replaces HdsAppFrame).
 *
 * Renders a sticky header at the top, main fills the remaining space,
 * footer sits in normal flow below.
 *
 * Usage:
 * ```hbs
 * <AppShell>
 *   <:header><AppHeader /></:header>
 *   <:main>{{outlet}}</:main>
 *   <:footer><AppFooter /></:footer>
 * </AppShell>
 * ```
 *
 * `<:footer>` is optional - omit it on screens where no footer is needed.
 */
export interface AppShellSignature {
  Args: object;
  Blocks: {
    header: [];
    main: [];
    footer: [];
  };
  Element: HTMLDivElement;
}

const AppShell: TOC<AppShellSignature> = <template>
  <div class={{cn.root}} ...attributes data-app-shell="root">
    {{#if (has-block "header")}}
      <header class={{cn.header}} data-app-shell="header">
        {{yield to="header"}}
      </header>
    {{/if}}

    <main class={{cn.main}} data-app-shell="main">
      {{yield to="main"}}
    </main>

    {{#if (has-block "footer")}}
      <footer class={{cn.footer}} data-app-shell="footer">
        {{yield to="footer"}}
      </footer>
    {{/if}}
  </div>
</template>;

export default AppShell;

declare module '@glint/ember-tsc/types' {
  export default interface Registry {
    AppShell: typeof AppShell;
  }
}
