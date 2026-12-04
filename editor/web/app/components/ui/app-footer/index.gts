import { BstLink, BstMonoParagraphXSmall } from '@bipboys/basestrom';
import Component from '@glimmer/component';
import config from 'showcase/config/environment';
import { t } from 'ember-intl';
import { cn, o } from './index.stylex';

interface AppFooterSignature {
  Element: HTMLElement;
  Args: {
    /**
     * CSS color value for the footer's background. When omitted the
     * footer is transparent and inherits its parent's background.
     *
     * Use this to match the footer to whatever surface it sits on
     * (e.g. the dark landing page background).
     */
    background?: string;
    /**
     * When true, switches text and link colors to high-contrast
     * variants suitable for a dark background. Defaults to `false`.
     */
    onDark?: boolean;
  };
}

const projectName = (config.APP?.['projectName'] as string) ?? 'QrCodes';

export default class AppFooterComponent extends Component<AppFooterSignature> {
  cn = cn;

  get year(): number {
    return new Date().getFullYear();
  }

  get projectName(): string {
    return projectName;
  }

  /** Inline style for the wrapper - only set when `@background` is passed. */
  get wrapperStyle(): string | undefined {
    return this.args.background
      ? `background-color:${this.args.background}`
      : undefined;
  }

  get copyrightOverrides(): typeof o.copyright | typeof o.copyrightOnDark {
    return this.args.onDark ? o.copyrightOnDark : o.copyright;
  }

  get navLinkOverrides(): typeof o.navLink | typeof o.navLinkOnDark {
    return this.args.onDark ? o.navLinkOnDark : o.navLink;
  }

  <template>
    <div class={{this.cn.wrapper}} style={{this.wrapperStyle}}>
      <footer class={{this.cn.footer}} ...attributes>
        <BstMonoParagraphXSmall @overrides={{this.copyrightOverrides}}>
          ©
          {{this.year}}
          {{this.projectName}}
        </BstMonoParagraphXSmall>

        <nav class={{this.cn.nav}}>
          <BstLink @href="/privacy" @overrides={{this.navLinkOverrides}}>
            {{t "footer.privacy"}}
          </BstLink>

          <BstLink @href="/cookies" @overrides={{this.navLinkOverrides}}>
            {{t "footer.cookies"}}
          </BstLink>

          <BstLink @href="/terms" @overrides={{this.navLinkOverrides}}>
            {{t "footer.terms"}}
          </BstLink>
        </nav>
      </footer>
    </div>
  </template>
}

declare module '@glint/ember-tsc/types' {
  export default interface Registry {
    AppFooter: typeof AppFooterComponent;
  }
}
