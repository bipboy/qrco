import { BstFormControl, BstInput } from '@bipboys/basestrom';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t, type IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  PhoneContent,
} from 'showcase/types/qr-editor';
import { phoneFieldSchema } from 'showcase/utils/content-schemas';
import { formatPhoneNumber } from 'showcase/utils/phone-validation';

export interface PhoneContentSignature {
  Args: {
    data: PhoneContent;
    onChange: (data: PhoneContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class PhoneContentComponent extends Component<PhoneContentSignature> {
  @service declare intl: IntlService;
  @tracked private _phone: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  get phone(): string {
    return this._phone ?? this.args.data.phone ?? '';
  }
  set phone(value: string) {
    this._phone = value;
  }

  get phoneError(): string | undefined {
    if (!this.isTouched) return undefined;
    const error =
      this.validationErrors['phone'] ?? this.args.externalErrors?.['phone'];
    return error ? this.intl.t(error) : undefined;
  }

  get forceValidationEffect(): undefined {
    if (this.args.forceValidation && !this.isTouched) {
      Promise.resolve().then(() => {
        if (this.isDestroying || this.isDestroyed) return;
        this.isTouched = true;
        this.validatePhone();
      });
    }
    return undefined;
  }

  @action handlePhoneChange(event: Event): void {
    const target = event.target as HTMLInputElement;
    this.phone = formatPhoneNumber(target.value);
    if (this.isTouched) this.validatePhone();
    this.args.onChange({ phone: this.phone });
  }

  @action handlePhoneBlur(): void {
    this.isTouched = true;
    this.validatePhone();
  }

  private validatePhone(): void {
    const result = phoneFieldSchema.safeParse({ phone: this.phone });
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
      @caption={{t "field.mobileWithoutCountryCode"}}
      @error={{this.phoneError}}
      as |fc|
    >
      <BstInput
        @id={{fc.controlId}}
        @type="tel"
        @value={{this.phone}}
        @placeholder="+7 (999) 123-45-67"
        @onChange={{this.handlePhoneChange}}
        @onBlur={{this.handlePhoneBlur}}
        @error={{fc.isError}}
        @inputMode="numeric"
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>
  </template>
}
