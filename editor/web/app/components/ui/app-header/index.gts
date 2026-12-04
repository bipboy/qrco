import { BstBlock, BstButton, BstLink } from '@bipboys/basestrom';
import { colors } from '@bipboys/basestrom/themes/vars.stylex';
import { on } from '@ember/modifier';
import type Owner from '@ember/owner';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import * as stylex from '@stylexjs/stylex';
import QrcoLogoComponent from 'showcase/components/qrco-logo/index.gts';
import type LocaleService from 'showcase/services/locale';
import { cn, o } from './index.stylex';

export const darkTheme = stylex.createTheme(colors, {});

export interface AppHeaderSignature {
  Args: object;
  Element: HTMLElement;
}

export default class AppHeader extends Component<AppHeaderSignature> {
  @service declare locale: LocaleService;

  constructor(owner: Owner, args: AppHeaderSignature['Args']) {
    super(owner, args);
  }

  cn = cn;
  darkTheme = darkTheme;

  get localeSwitchLabel(): string {
    return this.locale.intl.t('language.switch');
  }

  @action
  toggleLocale(): void {
    this.locale.toggleLocale();
  }

  <template>
    <BstBlock class={{this.cn.root}} ...attributes>
      <div class={{this.cn.start}}>
        <BstLink @href="/" @overrides={{o.logoLink}}>
          <QrcoLogoComponent @theme="dark" @size={{24}} />
        </BstLink>
      </div>
    </BstBlock>
  </template>
}
