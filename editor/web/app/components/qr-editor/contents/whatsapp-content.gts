import { BstFormControl, BstInput } from '@bipboys/basestrom';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t, type IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  WhatsAppContent,
} from 'showcase/types/qr-editor';
import { whatsappFieldSchema } from 'showcase/utils/content-schemas';

export interface WhatsAppContentSignature {
  Args: {
    data: WhatsAppContent;
    onChange: (data: WhatsAppContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class WhatsAppContentComponent extends Component<WhatsAppContentSignature> {
  @service declare intl: IntlService;
  @tracked private _phone: string | null = null;
  @tracked private _message: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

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

  private updateData = () => {
    this.args.onChange({
      phone: this.phone,
      message: this.message,
    });
  };

  @action handlePhoneChange(event: Event): void {
    this.phone = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handlePhoneBlur(): void {
    this.isTouched = true;
    this.validateAll();
  }

  @action handleMessageChange(event: Event): void {
    this.message = (event.target as HTMLInputElement).value;
    this.updateData();
  }

  private validateAll(): void {
    const result = whatsappFieldSchema.safeParse({
      phone: this.phone,
      message: this.message,
    });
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
      @label={{t "field.phone"}}
      @caption={{t "field.mobileInternational"}}
      @error={{this.err "phone"}}
      as |fc|
    >
      <BstInput
        @id={{fc.controlId}}
        @value={{this.phone}}
        @placeholder="+79001234567"
        @onChange={{this.handlePhoneChange}}
        @onBlur={{this.handlePhoneBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl @label={{t "field.message"}} as |fc|>
      <BstInput
        @id={{fc.controlId}}
        @value={{this.message}}
        @placeholder={{t "field.whatsappMessage"}}
        @onChange={{this.handleMessageChange}}
      />
    </BstFormControl>
  </template>
}
