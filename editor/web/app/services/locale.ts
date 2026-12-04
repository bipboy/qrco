import Service, { service } from '@ember/service';
import type { IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import { Settings as LuxonSettings } from 'luxon';

export const LOCALE_RU_RU = 'ru-RU';
export const LOCALE_EN_US = 'en-US';

export default class LocaleService extends Service {
  @service declare readonly intl: IntlService;

  @tracked private currentLocale = LOCALE_RU_RU;

  start() {
    const preferredLocale =
      typeof navigator !== 'undefined' &&
      navigator.language.toLowerCase().startsWith('en')
        ? LOCALE_EN_US
        : LOCALE_RU_RU;
    let storedLocale: string | null = null;
    try {
      storedLocale = localStorage.getItem('qrco.locale');
    } catch (error) {
      console.warn('Could not read the saved locale preference:', error);
    }
    this.setLocale(
      storedLocale === LOCALE_EN_US || storedLocale === LOCALE_RU_RU
        ? storedLocale
        : preferredLocale
    );
  }

  setLocale(locale = LOCALE_RU_RU) {
    this.currentLocale = locale;

    this.intl.setLocale([this.currentLocale]);
    if (typeof document !== 'undefined') {
      document.documentElement.lang = this.currentLocale;
      document.title = this.intl.t('page.title.editor');
    }
    try {
      localStorage.setItem('qrco.locale', this.currentLocale);
    } catch (error) {
      console.warn('Could not save the locale preference:', error);
    }

    LuxonSettings.defaultLocale = this.currentLocale;
  }

  toggleLocale(): void {
    this.setLocale(
      this.currentLocale === LOCALE_RU_RU ? LOCALE_EN_US : LOCALE_RU_RU
    );
  }

  get locale() {
    return this.currentLocale;
  }
}

declare module '@ember/service' {
  interface Registry {
    locale: LocaleService;
  }
}
