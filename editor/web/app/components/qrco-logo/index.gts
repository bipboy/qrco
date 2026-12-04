import type Owner from '@ember/owner';
import Component from '@glimmer/component';
import * as stylex from '@stylexjs/stylex';
import { eq } from 'ember-truth-helpers';

const styles = stylex.create({
  wrapper: {
    display: 'flex',
    alignItems: 'center',
    gap: '10px',
    flexShrink: 0,
    color: 'var(--token-color-foreground-primary)',
  },
  img: {
    width: '28px',
    height: '28px',
  },
  // size 14 variant for docker button
  'img-size-16': {
    width: '16px',
    height: '16px',
  },
  'img-size-20': {
    width: '20px',
    height: '20px',
  },

  'img-size-28': {
    width: '28px',
    height: '28px',
  },
  'img-size-32': {
    width: '32px',
    height: '32px',
  },
  'img-size-48': {
    width: '48px',
    height: '48px',
  },
});

interface QrcoLogoComponentSignature {
  Element: HTMLDivElement;
  Args: {
    size?: number;
    theme?: 'light' | 'dark';
  };
}

export default class QrcoLogoComponent extends Component<QrcoLogoComponentSignature> {
  wrapperClass = stylex.props(styles.wrapper).className;
  imgClass = stylex.props(styles.img).className;

  constructor(owner: Owner, args: QrcoLogoComponentSignature['Args']) {
    super(owner, args);

    if (args.size === 16) {
      this.imgClass = stylex.props(styles['img-size-16']).className;
    }
    if (args.size === 20) {
      this.imgClass = stylex.props(styles['img-size-20']).className;
    }
    if (args.size === 28) {
      this.imgClass = stylex.props(styles['img-size-28']).className;
    }
    if (args.size === 32) {
      this.imgClass = stylex.props(styles['img-size-32']).className;
    }
    if (args.size === 48) {
      this.imgClass = stylex.props(styles['img-size-48']).className;
    }
  }

  <template>
    <div class={{this.wrapperClass}} ...attributes>
      <img
        class={{this.imgClass}}
        src={{if (eq @theme "dark") "/white-logo.svg" "/logo.svg"}}
      />
    </div>
  </template>
}

declare module '@glint/ember-tsc/types' {
  export default interface Registry {
    QrcoLogo: typeof QrcoLogoComponent;
  }
}
