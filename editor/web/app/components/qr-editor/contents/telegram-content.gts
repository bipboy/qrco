import { BstFormControl, BstInput } from '@bipboys/basestrom';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t, type IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  TelegramContent,
} from 'showcase/types/qr-editor';
import { telegramFieldSchema } from 'showcase/utils/content-schemas';

export interface TelegramContentSignature {
  Args: {
    data: TelegramContent;
    onChange: (data: TelegramContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class TelegramContentComponent extends Component<TelegramContentSignature> {
  @service declare intl: IntlService;
  @tracked private _username: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  get username(): string {
    return this._username ?? this.args.data.username ?? '';
  }
  set username(v: string) {
    this._username = v;
  }

  get usernameError(): string | undefined {
    if (!this.isTouched) return undefined;
    const error =
      this.validationErrors['username'] ??
      this.args.externalErrors?.['username'];
    return error ? this.intl.t(error) : undefined;
  }

  get forceValidationEffect(): undefined {
    if (this.args.forceValidation && !this.isTouched) {
      Promise.resolve().then(() => {
        if (this.isDestroying || this.isDestroyed) return;
        this.isTouched = true;
        this.validateUsername();
      });
    }
    return undefined;
  }

  @action handleUsernameChange(event: Event): void {
    this.username = this.extractUsername(
      (event.target as HTMLInputElement).value
    );
    if (this.isTouched) this.validateUsername();
    this.args.onChange({ username: this.username });
  }

  @action handleUsernameBlur(): void {
    this.isTouched = true;
    this.validateUsername();
  }

  private extractUsername(value: string): string {
    if (!value) return '';
    let s = value.trim();
    for (const prefix of ['https://t.me/', 'http://t.me/', 't.me/']) {
      if (s.startsWith(prefix)) {
        s = s.substring(prefix.length);
        break;
      }
    }
    return s.split('/')[0] ?? '';
  }

  private validateUsername(): void {
    const result = telegramFieldSchema.safeParse({ username: this.username });
    if (result.success) {
      this.validationErrors = {};
    } else {
      const errors: Record<string, string> = {};
      result.error.issues.forEach((issue) => {
        const path =
          issue.path.length > 0 ? issue.path[0]!.toString() : '_global';
        errors[path] = issue.message ?? 'validation.invalid';
      });
      this.validationErrors = errors;
    }
    const isValid = Object.keys(this.validationErrors).length === 0;
    this.args.onValidationChange?.({
      isValid,
      errors: isValid ? null : this.validationErrors,
    });
  }

  <template>
    {{this.forceValidationEffect}}
    <BstFormControl
      @label="https://t.me/"
      @error={{this.usernameError}}
      as |fc|
    >
      <BstInput
        @id={{fc.controlId}}
        @value={{this.username}}
        @placeholder={{t "field.enterUsername"}}
        @onChange={{this.handleUsernameChange}}
        @onBlur={{this.handleUsernameBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>
  </template>
}
