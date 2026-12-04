import {
  BstCheckbox,
  BstFormControl,
  BstInput,
  BstRadio,
  BstRadioGroup,
} from '@bipboys/basestrom';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t, type IntlService } from 'ember-intl';
import { tracked } from '@glimmer/tracking';
import { eq } from 'ember-truth-helpers';
import type {
  ContentValidationResult,
  WifiContent,
} from 'showcase/types/qr-editor';
import { wifiFieldSchema } from 'showcase/utils/content-schemas';

export interface WifiContentSignature {
  Args: {
    data: WifiContent;
    onChange: (data: WifiContent) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class WifiContentComponent extends Component<WifiContentSignature> {
  @service declare intl: IntlService;
  @tracked private _ssid: string | null = null;
  @tracked private _password: string | null = null;
  @tracked private _encryption: 'WPA' | 'WEP' | 'nopass' | null = null;
  @tracked private _hidden: boolean | null = null;
  @tracked validationErrors: Record<string, string> = {};
  @tracked isTouched = false;

  get ssid(): string {
    return this._ssid ?? this.args.data.ssid ?? '';
  }
  set ssid(v: string) {
    this._ssid = v;
  }

  get password(): string {
    return this._password ?? this.args.data.password ?? '';
  }
  set password(v: string) {
    this._password = v;
  }

  get encryption(): 'WPA' | 'WEP' | 'nopass' {
    return this._encryption ?? this.args.data.encryption ?? 'WPA';
  }
  set encryption(v: 'WPA' | 'WEP' | 'nopass') {
    this._encryption = v;
  }

  get hidden(): boolean {
    return this._hidden ?? this.args.data.hidden ?? false;
  }
  set hidden(v: boolean) {
    this._hidden = v;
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
      ssid: this.ssid,
      password: this.password,
      encryption: this.encryption,
      hidden: this.hidden,
    });
  };

  @action handleSsidChange(event: Event): void {
    this.ssid = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handlePasswordChange(event: Event): void {
    this.password = (event.target as HTMLInputElement).value;
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleEncryptionChange(event: Event): void {
    const value = (event.target as HTMLInputElement).value as
      'WPA' | 'WEP' | 'nopass';
    this.encryption = value;
    if (value === 'nopass') this.password = '';
    if (this.isTouched) this.validateAll();
    this.updateData();
  }

  @action handleHiddenChange(event: Event): void {
    this.hidden = (event.target as HTMLInputElement).checked;
    this.updateData();
  }

  @action handleBlur(): void {
    this.isTouched = true;
    this.validateAll();
  }

  private validateAll(): void {
    const result = wifiFieldSchema.safeParse({
      ssid: this.ssid,
      password: this.password,
      encryption: this.encryption,
      hidden: this.hidden,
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

    <BstFormControl
      @label={{t "field.network"}}
      @error={{this.err "ssid"}}
      as |fc|
    >
      <BstInput
        @id={{fc.controlId}}
        @value={{this.ssid}}
        @placeholder={{t "field.network"}}
        @onChange={{this.handleSsidChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstFormControl @label={{t "field.encryption"}} as |fc|>
      <BstRadioGroup
        @value={{this.encryption}}
        @onChange={{this.handleEncryptionChange}}
        @name="wifi-encryption"
        as |group|
      >
        <BstRadio @group={{group}} @value="WPA">WPA/WPA2</BstRadio>
        <BstRadio @group={{group}} @value="WEP">WEP</BstRadio>
        <BstRadio @group={{group}} @value="nopass">{{t
            "field.noPassword"
          }}</BstRadio>
      </BstRadioGroup>
    </BstFormControl>

    <BstFormControl
      @label={{t "field.password"}}
      @error={{this.err "password"}}
      as |fc|
    >
      <BstInput
        @id={{fc.controlId}}
        @value={{this.password}}
        @placeholder={{t "field.enterPassword"}}
        @onChange={{this.handlePasswordChange}}
        @onBlur={{this.handleBlur}}
        @error={{fc.isError}}
        @disabled={{eq this.encryption "nopass"}}
        @aria-describedby={{fc.captionId}}
        @aria-errormessage={{fc.errorMessageId}}
      />
    </BstFormControl>

    <BstCheckbox @checked={{this.hidden}} @onChange={{this.handleHiddenChange}}>
      {{t "field.hiddenNetwork"}}
    </BstCheckbox>
  </template>
}
