import { BstFormControl, BstInput, BstTextarea } from '@bipboys/basestrom';
import { hash } from '@ember/helper';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t, type IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  MailContent,
} from 'showcase/types/qr-editor';
import { mailFieldSchema } from 'showcase/utils/content-schemas';

const BODY_MAX = 1024;

export interface MailContentSignature {
  Args: {
    data: MailContent;
    onChange: (data: MailContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class MailContentComponent extends Component<MailContentSignature> {
  @service declare intl: IntlService;
  @tracked private _email: string | null = null;
  @tracked private _subject: string | null = null;
  @tracked private _body: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  protected BODY_MAX = BODY_MAX;

  get email(): string {
    return this._email ?? this.args.data.email ?? '';
  }
  set email(v: string) {
    this._email = v;
  }

  get subject(): string {
    return this._subject ?? this.args.data.subject ?? '';
  }
  set subject(v: string) {
    this._subject = v;
  }

  get body(): string {
    return this._body ?? this.args.data.body ?? '';
  }
  set body(v: string) {
    this._body = v;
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

  @action handleEmailChange(event: Event): void {
    this.email = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleSubjectChange(event: Event): void {
    this.subject = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleBodyChange(event: Event): void {
    this.body = (event.target as HTMLTextAreaElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleBlur(): void {
    this.isTouched = true;
    this.validateAll();
  }

  private validateAll(): void {
    const result = mailFieldSchema.safeParse({
      email: this.email,
      subject: this.subject,
      body: this.body,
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
      email: this.email,
      subject: this.subject,
      body: this.body,
    });
  }

  <template>
    {{this.forceValidationEffect}}
    <BstFormControl @error={{this.err "email"}} as |fc|>
      <BstInput
        @id={{fc.controlId}}
        @type="email"
        @value={{this.email}}
        @placeholder="mail@example.com"
        @onChange={{this.handleEmailChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl @error={{this.err "subject"}} as |fc|>
      <BstInput
        @id={{fc.controlId}}
        @type="text"
        @value={{this.subject}}
        @placeholder={{t "field.emailSubject"}}
        @onChange={{this.handleSubjectChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl
      @label={{t "field.message"}}
      @caption={{t "field.messageLength1024"}}
      @error={{this.err "body"}}
      @counter={{hash length=this.body.length maxLength=this.BODY_MAX}}
      as |fc|
    >
      <BstTextarea
        @id={{fc.controlId}}
        @value={{this.body}}
        @placeholder={{t "field.messageText"}}
        @onChange={{this.handleBodyChange}}
        @error={{fc.isError}}
        rows={{10}}
        {{!-- @maxLength={{this.BODY_MAX}} --}}
        {{! @resize="vertical" }}
        aria-describedby={{fc.captionId}}
        aria-errormessage={{fc.errorMessageId}}
        {{! @glint-ignore }}
        {{on "blur" this.handleBlur}}
      />
    </BstFormControl>
  </template>
}
