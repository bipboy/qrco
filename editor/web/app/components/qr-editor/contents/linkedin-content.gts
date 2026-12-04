import { BstFormControl, BstInput } from '@bipboys/basestrom';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t, type IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  LinkedInContent,
} from 'showcase/types/qr-editor';
import { linkedinFieldSchema } from 'showcase/utils/content-schemas';

export interface LinkedInContentSignature {
  Args: {
    data: LinkedInContent;
    onChange: (data: LinkedInContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class LinkedInContentComponent extends Component<LinkedInContentSignature> {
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

  @action handleUsernameChange(event: Event): void {
    this.username = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.args.onChange({ username: this.username });
  }

  @action handleUsernameBlur(): void {
    this.isTouched = true;
    this.validateAll();
  }

  private validateAll(): void {
    const result = linkedinFieldSchema.safeParse({
      username: this.username,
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
      @label={{t "field.profileIdentifier"}}
      @caption={{t "field.linkedinUsernameHint"}}
      @error={{this.err "username"}}
      as |fc|
    >
      <BstInput
        @id={{fc.controlId}}
        @value={{this.username}}
        @placeholder="ivan-petrov"
        @onChange={{this.handleUsernameChange}}
        @onBlur={{this.handleUsernameBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>
  </template>
}
