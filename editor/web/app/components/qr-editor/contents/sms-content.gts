import { BstFormControl, BstInput, BstTextarea } from '@bipboys/basestrom';
import { hash } from '@ember/helper';
import { on } from '@ember/modifier';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t, type IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  SmsContent,
} from 'showcase/types/qr-editor';
import { smsFieldSchema } from 'showcase/utils/content-schemas';
import { formatPhoneNumber } from 'showcase/utils/phone-validation';

const MSG_MAX = 256;

export interface SmsContentSignature {
  Args: {
    data: SmsContent;
    onChange: (data: SmsContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class SmsContentComponent extends Component<SmsContentSignature> {
  @service declare intl: IntlService;
  @tracked private _phone: string | null = null;
  @tracked private _message: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  protected MSG_MAX = MSG_MAX;

  get phone(): string {
    return this._phone ?? this.args.data.phone ?? '';
  }
  set phone(v: string) {
    this._phone = v;
  }

  get message(): string {
    return this._message ?? this.args.data.message ?? '';
  }
  set message(v: string) {
    this._message = v;
  }

  err = (field: string): string | undefined => {
    if (!this.isTouched) return undefined;
    const error =
      this.validationErrors[field] ?? this.args.externalErrors?.[field];
    return error ? this.intl.t(error) : undefined;
  };

  get forceValidationEffect(): undefined {
    if (this.args.forceValidation && !this.isTouched) {
      Promise.resolve().then(() => {
        if (this.isDestroying || this.isDestroyed) return;
        this.isTouched = true;
        this.validateAll();
      });
    }
    return undefined;
  }

  @action handlePhoneChange(event: Event): void {
    this.phone = formatPhoneNumber((event.target as HTMLInputElement).value);
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleMessageChange(event: Event): void {
    this.message = (event.target as HTMLTextAreaElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleBlur(): void {
    this.isTouched = true;
    this.validateAll();
  }

  private validateAll(): void {
    const result = smsFieldSchema.safeParse({
      phone: this.phone,
      message: this.message,
    });
    if (result.success) {
      this.validationErrors = {};
    } else {
      const errors: Record<string, string> = {};
      result.error.issues.forEach((issue) => {
        const path =
          // @ts-expect-error
          issue.path.length > 0 ? issue.path[0].toString() : '_global';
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

  private updateData(): void {
    this.args.onChange({ phone: this.phone, message: this.message });
  }

  <template>
    {{this.forceValidationEffect}}

    <BstFormControl
      @caption={{t "field.mobileWithoutCountryCode"}}
      @error={{this.err "phone"}}
      as |fc|
    >
      <BstInput
        @id={{fc.controlId}}
        @type="tel"
        @value={{this.phone}}
        @placeholder="+7 (999) 123-45-67"
        @onChange={{this.handlePhoneChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @inputMode="numeric"
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl
      @label={{t "field.message"}}
      @caption={{t "field.messageLength256"}}
      @error={{this.err "message"}}
      @counter={{hash length=this.message.length maxLength=this.MSG_MAX}}
      as |fc|
    >
      <BstTextarea
        @id={{fc.controlId}}
        @value={{this.message}}
        @placeholder={{t "field.smsText"}}
        @onChange={{this.handleMessageChange}}
        @error={{fc.isError}}
        {{!-- @maxLength={{this.MSG_MAX}} --}}
        {{! @resize="vertical" }}
        aria-describedby={{fc.captionId}}
        aria-errormessage={{fc.errorMessageId}}
        {{! @glint-ignore }}
        {{on "blur" this.handleBlur}}
      />
    </BstFormControl>
  </template>
}
