import type ApplicationInstance from '@ember/application/instance';
import type { IntlService } from 'ember-intl';
import type LocaleService from 'showcase/services/locale';
import english from 'showcase/translations/en-us.json';
import russian from 'showcase/translations/ru-ru.json';

export function initialize(application: ApplicationInstance): void {
  const intl = application.lookup('service:intl') as IntlService;
  intl.addTranslations('en-US', english);
  intl.addTranslations('ru-RU', russian);
  const locale = application.lookup('service:locale') as LocaleService;
  locale.start();
}

export default { initialize };
