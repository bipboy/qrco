import { BstFormControl, BstTextarea } from '@bipboys/basestrom';
import { hash } from '@ember/helper';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t, type IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  TextContent,
} from 'showcase/types/qr-editor';
import { textFieldSchema } from 'showcase/utils/content-schemas';

const TEXT_MAX = 1000;

export interface TextContentSignature {
  Args: {
    data: TextContent;
    onChange: (data: TextContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class TextContentComponent extends Component<TextContentSignature> {
  @service declare intl: IntlService;
  @tracked private _text: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  protected TEXT_MAX = TEXT_MAX;

  get text(): string {
    return this._text ?? this.args.data.text ?? '';
  }
  set text(value: string) {
    this._text = value;
  }

  get textError(): string | undefined {
    if (!this.isTouched) return undefined;
    const error =
      this.validationErrors['text'] ?? this.args.externalErrors?.['text'];
    return error ? this.intl.t(error) : undefined;
  }

  get forceValidationEffect(): undefined {
    if (this.args.forceValidation && !this.isTouched) {
      Promise.resolve().then(() => {
        if (this.isDestroying || this.isDestroyed) return;
        this.isTouched = true;
        this.validateText();
      });
    }
    return undefined;
  }

  @action handleTextChange(event: Event): void {
    const target = event.target as HTMLTextAreaElement;
    this.text = target.value;
    if (this.isTouched) this.validateText();
    this.args.onChange({ text: this.text });
  }

  @action handleTextBlur(): void {
    this.isTouched = true;
    this.validateText();
  }

  private validateText(): void {
    const result = textFieldSchema.safeParse({ text: this.text });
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
      @label={{t "field.message"}}
      @caption={{t "field.messageLength1000"}}
      @error={{this.textError}}
      @counter={{hash length=this.text.length maxLength=this.TEXT_MAX}}
      as |fc|
    >
      <BstTextarea
        @rows={{10}}
        @size="compact"
        @id={{fc.controlId}}
        @value={{this.text}}
        @onChange={{this.handleTextChange}}
        @error={{fc.isError}}
        {{! @resize="vertical" }}
        aria-describedby={{fc.captionId}}
        aria-errormessage={{fc.errorMessageId}}
        {{! @glint-ignore }}
        {{on "blur" this.handleTextBlur}}
      />
    </BstFormControl>
  </template>
}
