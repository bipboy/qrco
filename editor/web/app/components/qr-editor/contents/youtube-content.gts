import { BstFormControl, BstInput } from '@bipboys/basestrom';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t, type IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  YouTubeContent,
} from 'showcase/types/qr-editor';
import { youtubeFieldSchema } from 'showcase/utils/content-schemas';

export interface YouTubeContentSignature {
  Args: {
    data: YouTubeContent;
    onChange: (data: YouTubeContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class YouTubeContentComponent extends Component<YouTubeContentSignature> {
  @service declare intl: IntlService;
  @tracked private _url: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  get url(): string {
    return this._url ?? this.args.data.url ?? '';
  }
  set url(v: string) {
    this._url = v;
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
        this.validateUrl();
      });
    }
    return undefined;
  }

  @action handleUrlChange(event: Event): void {
    this.url = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateUrl();
    this.args.onChange({ url: this.url });
  }

  @action handleUrlBlur(): void {
    this.isTouched = true;
    this.validateUrl();
  }

  private validateUrl(): void {
    const result = youtubeFieldSchema.safeParse({ url: this.url });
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
      @label={{t "field.videoLink"}}
      @error={{this.urlError}}
      as |fc|
    >
      <BstInput
        @id={{fc.controlId}}
        @type="url"
        @value={{this.url}}
        @placeholder="https://youtube.com/watch?v=..."
        @onChange={{this.handleUrlChange}}
        @onBlur={{this.handleUrlBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>
  </template>
}
