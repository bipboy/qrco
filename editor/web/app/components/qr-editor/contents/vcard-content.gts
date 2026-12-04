import { BstFormControl, BstInput } from '@bipboys/basestrom';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t, type IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  VCardContent,
} from 'showcase/types/qr-editor';
import { vcardFieldSchema } from 'showcase/utils/content-schemas';
import { formatPhoneNumber } from 'showcase/utils/phone-validation';

export interface VCardContentSignature {
  Args: {
    data: VCardContent;
    onChange: (data: VCardContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class VCardContentComponent extends Component<VCardContentSignature> {
  @service declare intl: IntlService;
  @tracked private _firstName: string | null = null;
  @tracked private _lastName: string | null = null;
  @tracked private _organization: string | null = null;
  @tracked private _phone: string | null = null;
  @tracked private _email: string | null = null;
  @tracked private _url: string | null = null;
  @tracked private _address: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  get firstName(): string {
    return this._firstName ?? this.args.data.firstName ?? '';
  }
  set firstName(v: string) {
    this._firstName = v;
  }

  get lastName(): string {
    return this._lastName ?? this.args.data.lastName ?? '';
  }
  set lastName(v: string) {
    this._lastName = v;
  }

  get organization(): string {
    return this._organization ?? this.args.data.organization ?? '';
  }
  set organization(v: string) {
    this._organization = v;
  }

  get phone(): string {
    return this._phone ?? this.args.data.phone ?? '';
  }
  set phone(v: string) {
    this._phone = v;
  }

  get email(): string {
    return this._email ?? this.args.data.email ?? '';
  }
  set email(v: string) {
    this._email = v;
  }

  get url(): string {
    return this._url ?? this.args.data.url ?? '';
  }
  set url(v: string) {
    this._url = v;
  }

  get address(): string {
    return this._address ?? this.args.data.address ?? '';
  }
  set address(v: string) {
    this._address = v;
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

  @action handleFirstNameChange(event: Event): void {
    this.firstName = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleLastNameChange(event: Event): void {
    this.lastName = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleOrganizationChange(event: Event): void {
    this.organization = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handlePhoneChange(event: Event): void {
    this.phone = formatPhoneNumber((event.target as HTMLInputElement).value);
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleEmailChange(event: Event): void {
    this.email = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleUrlChange(event: Event): void {
    this.url = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleAddressChange(event: Event): void {
    this.address = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleBlur(): void {
    this.isTouched = true;
    this.validateAll();
  }

  private validateAll(): void {
    const result = vcardFieldSchema.safeParse({
      firstName: this.firstName,
      lastName: this.lastName,
      organization: this.organization,
      phone: this.phone,
      email: this.email,
      url: this.url,
      address: this.address,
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
    this.args.onChange({
      firstName: this.firstName,
      lastName: this.lastName,
      organization: this.organization,
      phone: this.phone,
      email: this.email,
      url: this.url,
      address: this.address,
    });
  }

  <template>
    {{this.forceValidationEffect}}
    <div class="content-form__grid">
      <BstFormControl @error={{this.err "firstName"}} as |fc|>
        <BstInput
          @id={{fc.controlId}}
          @value={{this.firstName}}
          @placeholder={{t "field.firstName"}}
          @onChange={{this.handleFirstNameChange}}
          @onBlur={{this.handleBlur}}
          @error={{fc.isError}}
          @aria-describedby={{fc.captionId}}
          @aria-errormessage={{fc.errorMessageId}}
        />
      </BstFormControl>

      <BstFormControl @error={{this.err "lastName"}} as |fc|>
        <BstInput
          @id={{fc.controlId}}
          @value={{this.lastName}}
          @placeholder={{t "field.lastName"}}
          @onChange={{this.handleLastNameChange}}
          @onBlur={{this.handleBlur}}
          @error={{fc.isError}}
          @aria-describedby={{fc.captionId}}
          @aria-errormessage={{fc.errorMessageId}}
        />
      </BstFormControl>
    </div>

    <BstFormControl @error={{this.err "organization"}} as |fc|>
      <BstInput
        @id={{fc.controlId}}
        @value={{this.organization}}
        @placeholder={{t "field.company"}}
        @onChange={{this.handleOrganizationChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl @error={{this.err "phone"}} as |fc|>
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

    <BstFormControl @error={{this.err "email"}} as |fc|>
      <BstInput
        @id={{fc.controlId}}
        @type="email"
        @value={{this.email}}
        @placeholder="example@mail.com"
        @onChange={{this.handleEmailChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl @error={{this.err "url"}} as |fc|>
      <BstInput
        @id={{fc.controlId}}
        @type="url"
        @value={{this.url}}
        @placeholder="https://example.com"
        @onChange={{this.handleUrlChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl @error={{this.err "address"}} as |fc|>
      <BstInput
        @id={{fc.controlId}}
        @value={{this.address}}
        @placeholder={{t "field.address"}}
        @onChange={{this.handleAddressChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>
  </template>
}
