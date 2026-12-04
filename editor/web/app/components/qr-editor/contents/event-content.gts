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
  EventContent,
} from 'showcase/types/qr-editor';
import { eventFieldSchema } from 'showcase/utils/content-schemas';

const DESC_MAX = 256;

export interface EventContentSignature {
  Args: {
    data: EventContent;
    onChange: (data: EventContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class EventContentComponent extends Component<EventContentSignature> {
  @service declare intl: IntlService;
  @tracked private _title: string | null = null;
  @tracked private _location: string | null = null;
  @tracked private _startDate: string | null = null;
  @tracked private _endDate: string | null = null;
  @tracked private _description: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  protected DESC_MAX = DESC_MAX;

  get title(): string {
    return this._title ?? this.args.data.title ?? '';
  }
  set title(v: string) {
    this._title = v;
  }

  get location(): string {
    return this._location ?? this.args.data.location ?? '';
  }
  set location(v: string) {
    this._location = v;
  }

  get startDate(): string {
    return this._startDate ?? this.args.data.startDate ?? '';
  }
  set startDate(v: string) {
    this._startDate = v;
  }

  get endDate(): string {
    return this._endDate ?? this.args.data.endDate ?? '';
  }
  set endDate(v: string) {
    this._endDate = v;
  }

  get description(): string {
    return this._description ?? this.args.data.description ?? '';
  }
  set description(v: string) {
    this._description = v;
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
      title: this.title,
      location: this.location,
      startDate: this.startDate,
      endDate: this.endDate,
      description: this.description,
    });
  };

  @action handleTitleChange(event: Event): void {
    this.title = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleLocationChange(event: Event): void {
    this.location = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleStartDateChange(event: Event): void {
    this.startDate = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleEndDateChange(event: Event): void {
    this.endDate = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleDescriptionChange(event: Event): void {
    this.description = (event.target as HTMLTextAreaElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleBlur(): void {
    this.isTouched = true;
    this.validateAll();
  }

  private validateAll(): void {
    const result = eventFieldSchema.safeParse({
      title: this.title,
      location: this.location,
      startDate: this.startDate,
      endDate: this.endDate,
      description: this.description,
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

  <template>
    {{this.forceValidationEffect}}
    <BstFormControl @error={{this.err "title"}} as |fc|>
      <BstInput
        @id={{fc.controlId}}
        @value={{this.title}}
        @placeholder={{t "field.enterEventTitle"}}
        @onChange={{this.handleTitleChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl @error={{this.err "location"}} as |fc|>
      <BstInput
        @id={{fc.controlId}}
        @value={{this.location}}
        @placeholder={{t "field.eventLocation"}}
        @onChange={{this.handleLocationChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl
      @label={{t "field.startDateTime"}}
      @error={{this.err "startDate"}}
      as |fc|
    >
      <BstInput
        @id={{fc.controlId}}
        @type="datetime-local"
        @value={{this.startDate}}
        @onChange={{this.handleStartDateChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl
      @label={{t "field.endDateTime"}}
      @error={{this.err "endDate"}}
      as |fc|
    >
      <BstInput
        @id={{fc.controlId}}
        @type="datetime-local"
        @value={{this.endDate}}
        @onChange={{this.handleEndDateChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl
      @label={{t "field.description"}}
      @error={{this.err "description"}}
      @counter={{hash length=this.description.length maxLength=this.DESC_MAX}}
      as |fc|
    >
      <BstTextarea
        @id={{fc.controlId}}
        @value={{this.description}}
        @placeholder={{t "field.eventDescription"}}
        @onChange={{this.handleDescriptionChange}}
        @error={{fc.isError}}
        {{!-- @maxLength={{this.DESC_MAX}}
          @resize="vertical" --}}
        aria-describedby={{fc.captionId}}
        aria-errormessage={{fc.errorMessageId}}
        {{! @glint-ignore }}
        @rows={{10}}
        {{on "blur" this.handleBlur}}
      />
    </BstFormControl>
  </template>
}
