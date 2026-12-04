import { BstFormControl, BstInput } from '@bipboys/basestrom';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t, type IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import type {
  ContentValidationResult,
  LitecoinContent,
} from 'showcase/types/qr-editor';
import { litecoinFieldSchema } from 'showcase/utils/content-schemas';

export interface LitecoinContentSignature {
  Args: {
    data: LitecoinContent;
    onChange: (data: LitecoinContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class LitecoinContentComponent extends Component<LitecoinContentSignature> {
  @service declare intl: IntlService;
  @tracked private _address: string | null = null;
  @tracked private _amount: string | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  get address(): string {
    return this._address ?? this.args.data.address ?? '';
  }
  set address(v: string) {
    this._address = v;
  }

  get amount(): string {
    return this._amount ?? this.args.data.amount ?? '';
  }
  set amount(v: string) {
    this._amount = v;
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
      address: this.address,
      amount: this.amount,
    });
  };

  @action handleAddressChange(event: Event): void {
    this.address = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleAddressBlur(): void {
    this.isTouched = true;
    this.validateAll();
  }

  @action handleAmountChange(event: Event): void {
    this.amount = (event.target as HTMLInputElement).value;
    this.updateData();
  }

  private validateAll(): void {
    const result = litecoinFieldSchema.safeParse({
      address: this.address,
      amount: this.amount,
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
      @label={{t "field.walletAddress"}}
      @caption={{t "field.litecoinAddressHint"}}
      @error={{this.err "address"}}
      as |fc|
    >
      <BstInput
        @id={{fc.controlId}}
        @value={{this.address}}
        @placeholder="ltc1qw508d6qejxtdg4y5r3zarvary0c5xw7kgmn4n9"
        @onChange={{this.handleAddressChange}}
        @onBlur={{this.handleAddressBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl @label={{t "field.amount.LTC"}} as |fc|>
      <BstInput
        @id={{fc.controlId}}
        @value={{this.amount}}
        @placeholder="0.5"
        @onChange={{this.handleAmountChange}}
      />
    </BstFormControl>
  </template>
}
