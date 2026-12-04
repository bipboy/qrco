import { BstFormControl, BstInput } from '@bipboys/basestrom';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import type { IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  GeolocationContent,
} from 'showcase/types/qr-editor';
import { geolocationFieldSchema } from 'showcase/utils/content-schemas';

export interface GeolocationContentSignature {
  Args: {
    data: GeolocationContent;
    onChange: (data: GeolocationContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class GeolocationContentComponent extends Component<GeolocationContentSignature> {
  @service declare intl: IntlService;
  @tracked private _latitude: string | null = null;
  @tracked private _longitude: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  get latitude(): string {
    return this._latitude ?? this.args.data.latitude ?? '';
  }
  set latitude(v: string) {
    this._latitude = v;
  }

  get longitude(): string {
    return this._longitude ?? this.args.data.longitude ?? '';
  }
  set longitude(v: string) {
    this._longitude = v;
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

  @action handleLatitudeChange(event: Event): void {
    this.latitude = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleLongitudeChange(event: Event): void {
    this.longitude = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleBlur(): void {
    this.isTouched = true;
    this.validateAll();
  }

  private validateAll(): void {
    const result = geolocationFieldSchema.safeParse({
      latitude: this.latitude,
      longitude: this.longitude,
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
    this.args.onChange({ latitude: this.latitude, longitude: this.longitude });
  }

  <template>
    {{this.forceValidationEffect}}
    <div class="content-form__grid">
      <BstFormControl @error={{this.err "latitude"}} as |fc|>
        <BstInput
          @id={{fc.controlId}}
          @value={{this.latitude}}
          @placeholder="55.751244"
          @onChange={{this.handleLatitudeChange}}
          @onBlur={{this.handleBlur}}
          @error={{fc.isError}}
          @aria-describedby={{fc.captionId}}
          @aria-errormessage={{fc.errorMessageId}}
        />
      </BstFormControl>

      <BstFormControl @error={{this.err "longitude"}} as |fc|>
        <BstInput
          @id={{fc.controlId}}
          @value={{this.longitude}}
          @placeholder="37.618423"
          @onChange={{this.handleLongitudeChange}}
          @onBlur={{this.handleBlur}}
          @error={{fc.isError}}
          @aria-describedby={{fc.captionId}}
          @aria-errormessage={{fc.errorMessageId}}
        />
      </BstFormControl>
    </div>
  </template>
}
