import { BstFormControl, BstInput } from '@bipboys/basestrom';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import type { IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  OkContent,
} from 'showcase/types/qr-editor';
import { okFieldSchema } from 'showcase/utils/content-schemas';

export interface OkContentSignature {
  Args: {
    data: OkContent;
    onChange: (data: OkContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class OkContentComponent extends Component<OkContentSignature> {
  @service declare intl: IntlService;
  @tracked private _profileId: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  get profileId(): string {
    return this._profileId ?? this.args.data.url ?? '';
  }
  set profileId(v: string) {
    this._profileId = v;
  }

  get urlError(): string | undefined {
    if (!this.isTouched) return undefined;
    const error =
      this.validationErrors['url'] ?? this.args.externalErrors?.['url'];
    return error ? this.intl.t(error) : undefined;
  }

  get forceValidationEffect(): undefined {
    if (this.args.forceValidation && !this.isTouched) {
      Promise.resolve().then(() => {
        if (this.isDestroying || this.isDestroyed) return;
        this.isTouched = true;
        this.validateProfileId();
      });
    }
    return undefined;
  }

  @action handleProfileIdChange(event: Event): void {
    this.profileId = this.extractProfileId(
      (event.target as HTMLInputElement).value
    );
    if (this.isTouched) this.validateProfileId();
    this.args.onChange({ url: this.profileId });
  }

  @action handleProfileIdBlur(): void {
    this.isTouched = true;
    this.validateProfileId();
  }

  private extractProfileId(value: string): string {
    if (!value) return '';
    let s = value.trim();
    for (const prefix of [
      'https://ok.ru/profile/',
      'http://ok.ru/profile/',
      'ok.ru/profile/',
    ]) {
      if (s.startsWith(prefix)) {
        s = s.substring(prefix.length);
        break;
      }
    }
    return s.split('/')[0] ?? '';
  }

  private validateProfileId(): void {
    const result = okFieldSchema.safeParse({ url: this.profileId });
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
      @label="https://ok.ru/profile/"
      @error={{this.urlError}}
      as |fc|
    >
      <BstInput
        @id={{fc.controlId}}
        @value={{this.profileId}}
        @placeholder="1234567890"
        @onChange={{this.handleProfileIdChange}}
        @onBlur={{this.handleProfileIdBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>
  </template>
}
