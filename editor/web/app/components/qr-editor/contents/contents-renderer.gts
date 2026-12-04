import Component from '@glimmer/component';
import { eq } from 'ember-truth-helpers';
import type {
  ContentData,
  ContentValidationResult,
} from 'showcase/types/qr-editor';
import BitcoinContentComponent from './bitcoin-content.gts';
import BnbContentComponent from './bnb-content.gts';
import BoostyContentComponent from './boosty-content.gts';
import CardanoContentComponent from './cardano-content.gts';
import DzenContentComponent from './dzen-content.gts';
import EthereumContentComponent from './ethereum-content.gts';
import EventContentComponent from './event-content';
import GeolocationContentComponent from './geolocation-content';
import InstagramContentComponent from './instagram-content.gts';
import LinkedInContentComponent from './linkedin-content.gts';
import LitecoinContentComponent from './litecoin-content.gts';
import MailContentComponent from './mail-content';
import MaxContentComponent from './max-content.gts';
import OkContentComponent from './ok-content';
import PhoneContentComponent from './phone-content';
import RutubeContentComponent from './rutube-content';
import SmsContentComponent from './sms-content';
import SolanaContentComponent from './solana-content.gts';
import TelegramContentComponent from './telegram-content';
import TextContentComponent from './text-content';
import TikTokContentComponent from './tiktok-content.gts';
import TonContentComponent from './ton-content.gts';
import TronContentComponent from './tron-content.gts';
import UrlContentComponent from './url-content';
import UsdcContentComponent from './usdc-content.gts';
import UsdtContentComponent from './usdt-content.gts';
import VCardContentComponent from './vcard-content';
import VkContentComponent from './vk-content';
import VkVideoContentComponent from './vkvideo-content';
import WhatsAppContentComponent from './whatsapp-content.gts';
import WifiContentComponent from './wifi-content';
import XrpContentComponent from './xrp-content.gts';
import YouTubeContentComponent from './youtube-content.gts';

export interface ContentsRendererSignature {
  Args: {
    component?: string;
    data: any;
    onChange: (data: any) => void;
    onValidationChange?: (result: ContentValidationResult) => void;
    forceValidation?: boolean;
    externalErrors?: Record<string, string> | null;
  };
}

export default class ContentsRendererComponent extends Component<ContentsRendererSignature> {
  protected UrlContentComponent = UrlContentComponent;
  protected TextContentComponent = TextContentComponent;
  protected MailContentComponent = MailContentComponent;
  protected PhoneContentComponent = PhoneContentComponent;
  protected SmsContentComponent = SmsContentComponent;
  protected VCardContentComponent = VCardContentComponent;
  protected GeolocationContentComponent = GeolocationContentComponent;
  protected TelegramContentComponent = TelegramContentComponent;
  protected MaxContentComponent = MaxContentComponent;
  protected VkContentComponent = VkContentComponent;
  protected OkContentComponent = OkContentComponent;
  protected VkVideoContentComponent = VkVideoContentComponent;
  protected RutubeContentComponent = RutubeContentComponent;
  protected YouTubeContentComponent = YouTubeContentComponent;
  protected WifiContentComponent = WifiContentComponent;
  protected EventContentComponent = EventContentComponent;
  protected BitcoinContentComponent = BitcoinContentComponent;
  protected EthereumContentComponent = EthereumContentComponent;
  protected UsdtContentComponent = UsdtContentComponent;
  protected TonContentComponent = TonContentComponent;
  protected SolanaContentComponent = SolanaContentComponent;
  protected TronContentComponent = TronContentComponent;
  protected LitecoinContentComponent = LitecoinContentComponent;
  protected BnbContentComponent = BnbContentComponent;
  protected CardanoContentComponent = CardanoContentComponent;
  protected XrpContentComponent = XrpContentComponent;
  protected UsdcContentComponent = UsdcContentComponent;
  protected WhatsAppContentComponent = WhatsAppContentComponent;
  protected InstagramContentComponent = InstagramContentComponent;
  protected TikTokContentComponent = TikTokContentComponent;
  protected LinkedInContentComponent = LinkedInContentComponent;
  protected DzenContentComponent = DzenContentComponent;
  protected BoostyContentComponent = BoostyContentComponent;

  protected eq = eq;

  protected get data(): ContentData | null {
    return this.args.data;
  }

  <template>
    {{#if (eq @component "url")}}
      {{#if @data}}
        <this.UrlContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "text")}}
      {{#if @data}}
        <this.TextContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "mail")}}
      {{#if @data}}
        <this.MailContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "phone")}}
      {{#if @data}}
        <this.PhoneContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "sms")}}
      {{#if @data}}
        <this.SmsContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "vcard")}}
      {{#if @data}}
        <this.VCardContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "geolocation")}}
      {{#if @data}}
        <this.GeolocationContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "telegram")}}
      {{#if @data}}
        <this.TelegramContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "max")}}
      {{#if @data}}
        <this.MaxContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "vk")}}
      {{#if @data}}
        <this.VkContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "ok")}}
      {{#if @data}}
        <this.OkContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "vkvideo")}}
      {{#if @data}}
        <this.VkVideoContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "rutube")}}
      {{#if @data}}
        <this.RutubeContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "wifi")}}
      {{#if @data}}
        <this.WifiContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "youtube")}}
      {{#if @data}}
        <this.YouTubeContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "event")}}
      {{#if @data}}
        <this.EventContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "bitcoin")}}
      {{#if @data}}
        <this.BitcoinContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "ethereum")}}
      {{#if @data}}
        <this.EthereumContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "usdt")}}
      {{#if @data}}
        <this.UsdtContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "ton")}}
      {{#if @data}}
        <this.TonContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "solana")}}
      {{#if @data}}
        <this.SolanaContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "tron")}}
      {{#if @data}}
        <this.TronContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "litecoin")}}
      {{#if @data}}
        <this.LitecoinContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "bnb")}}
      {{#if @data}}
        <this.BnbContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "cardano")}}
      {{#if @data}}
        <this.CardanoContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "xrp")}}
      {{#if @data}}
        <this.XrpContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "usdc")}}
      {{#if @data}}
        <this.UsdcContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "whatsapp")}}
      {{#if @data}}
        <this.WhatsAppContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "instagram")}}
      {{#if @data}}
        <this.InstagramContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "tiktok")}}
      {{#if @data}}
        <this.TikTokContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "linkedin")}}
      {{#if @data}}
        <this.LinkedInContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "dzen")}}
      {{#if @data}}
        <this.DzenContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{else if (eq @component "boosty")}}
      {{#if @data}}
        <this.BoostyContentComponent
          @data={{@data}}
          @onChange={{@onChange}}
          @onValidationChange={{@onValidationChange}}
          @forceValidation={{@forceValidation}}
          @externalErrors={{@externalErrors}}
        />
      {{/if}}
    {{/if}}
  </template>
}
