import { BstFormControl, BstInput } from '@bipboys/basestrom';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t, type IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  VkContent,
} from 'showcase/types/qr-editor';
import { vkFieldSchema } from 'showcase/utils/content-schemas';

export interface VkContentSignature {
  Args: {
    data: VkContent;
    onChange: (data: VkContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class VkContentComponent extends Component<VkContentSignature> {
  @service declare intl: IntlService;
  @tracked private _username: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  get username(): string {
    return this._username ?? this.args.data.url ?? '';
  }
  set username(v: string) {
    this._username = v;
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
    this.args.onChange({ url: this.username });
  }

  @action handleUsernameBlur(): void {
    this.isTouched = true;
    this.validateUsername();
  }

  private extractUsername(value: string): string {
    if (!value) return '';
    let s = value.trim();
    for (const prefix of ['https://vk.ru/', 'http://vk.ru/', 'vk.ru/']) {
      if (s.startsWith(prefix)) {
        s = s.substring(prefix.length);
        break;
      }
    }
    return s.split('/')[0] ?? '';
  }

  private validateUsername(): void {
    const result = vkFieldSchema.safeParse({ url: this.username });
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
    <BstFormControl @label="https://vk.ru/" @error={{this.urlError}} as |fc|>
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
