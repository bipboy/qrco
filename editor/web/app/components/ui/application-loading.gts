import { BstSpinner } from '@bipboys/basestrom';
import Component from '@glimmer/component';
import { t } from 'ember-intl';
import { cn } from './application-loading.stylex';

type Bg = 'black' | 'white';

interface ApplicationLoadingComponentSignature {
  Args: {
    bgColor?: Bg;
  };
  Element: HTMLDivElement;
}

export default class ApplicationLoadingComponent extends Component<ApplicationLoadingComponentSignature> {
  get rootClass(): string | undefined {
    return this.args.bgColor === 'black' ? cn.rootBlack : cn.rootWhite;
  }

  <template>
    <div class={{this.rootClass}} ...attributes>
      <BstSpinner @size="medium" aria-label={{t "app.loading"}} />
    </div>
  </template>
}

declare module '@glint/ember-tsc/types' {
  export default interface Registry {
    ApplicationLoading: typeof ApplicationLoadingComponent;
  }
}
