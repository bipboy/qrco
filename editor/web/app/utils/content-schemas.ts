import { z } from 'zod';
import { validatePhone } from './phone-validation';

// Base validators

const requiredString = (fieldKey: string) =>
  z.string().min(1, `validation.required.${fieldKey}`);

const maxLength = (max: number) => `validation.maxLength.${max}`;

const optionalString = z.string().optional();

// Content schemas

// URL (shared by simple URL content types)
export const urlSchema = z.object({
  url: z
    .url('validation.url.invalid')
    .min(1, 'validation.required.url')
    .max(1024, maxLength(1024)),
});

// VK (username)
export const vkSchema = z.object({
  url: z
    .string()
    .min(1, 'validation.required.username')
    .max(256, maxLength(256)),
});

// VK Video (validate vkvideo.ru domain)
export const vkVideoSchema = z.object({
  url: z
    .string()
    .min(1, 'validation.required.link')
    .url('validation.url.invalid')
    .refine((url) => url.includes('vkvideo.ru'), 'validation.videoHost.vk'),
});

// Rutube (validate rutube.ru domain)
export const rutubeSchema = z.object({
  url: z
    .string()
    .min(1, 'validation.required.link')
    .url('validation.url.invalid')
    .refine((url) => url.includes('rutube.ru'), 'validation.videoHost.rutube'),
});

// YouTube (validate youtube.com or youtu.be domain)
export const youtubeSchema = z.object({
  url: z
    .string()
    .min(1, 'validation.required.link')
    .url('validation.url.invalid')
    .refine(
      (url) => url.includes('youtube.com') || url.includes('youtu.be'),
      'validation.videoHost.youtube'
    ),
});

// OK (numeric profile ID)
export const okSchema = z.object({
  url: z
    .string()
    .min(1, 'validation.required.profileId')
    .regex(/^\d{1,32}$/, 'validation.profileId.numeric'),
});

// Max (username)
export const maxSchema = z.object({
  username: z
    .string()
    .min(1, 'validation.required.usernameOrChannel')
    .regex(/^[a-zA-Z0-9_]{3,32}$/, 'validation.username.invalid'),
});

// Text
export const textSchema = z.object({
  text: requiredString('text').max(1000, maxLength(1000)),
});

// Email (detailed format with separate fields)
export const mailSchema = z.object({
  email: z
    .email('validation.email.invalid')
    .min(1, 'validation.required.email')
    .max(256, maxLength(256)),
  subject: z.string().max(256, maxLength(256)).optional(),
  body: z.string().max(1024, maxLength(1024)).optional(),
});

// Phone
export const phoneSchema = z.object({
  phone: z
    .string()
    .min(1, 'validation.required.phone')
    .refine(
      (phone) => validatePhone(phone) === null,
      // @ts-expect-error
      (phone) => ({
        message: validatePhone(phone) || 'validation.phone.invalid',
      })
    ),
});

// SMS
export const smsSchema = z.object({
  phone: phoneSchema.shape.phone,
  message: optionalString,
});

// VCard (business card)
export const vcardSchema = z
  .object({
    firstName: optionalString,
    lastName: optionalString,
    organization: optionalString,
    phone: optionalString,
    email: z.email('validation.email.invalid').optional().or(z.literal('')),
    url: z.url('validation.url.invalid').optional().or(z.literal('')),
    address: optionalString,
  })
  .refine((data) => data.firstName || data.lastName, {
    message: 'validation.vcard.name',
    path: ['firstName'],
  });

// Geolocation
export const geolocationSchema = z.object({
  latitude: z
    .string()
    .min(1, 'validation.required.latitude')
    .refine((val) => !Number.isNaN(Number(val)), 'validation.latitude.numeric')
    .refine((val) => {
      const num = Number(val);
      return num >= -90 && num <= 90;
    }, 'validation.latitude.range'),
  longitude: z
    .string()
    .min(1, 'validation.required.longitude')
    .refine((val) => !Number.isNaN(Number(val)), 'validation.longitude.numeric')
    .refine((val) => {
      const num = Number(val);
      return num >= -180 && num <= 180;
    }, 'validation.longitude.range'),
});

// Telegram (username)
export const telegramSchema = z.object({
  username: requiredString('username'),
});

// WhatsApp (phone + optional message)
export const whatsappSchema = z.object({
  phone: z
    .string()
    .min(1, 'validation.required.phone')
    .regex(/^\+?\d{10,15}$/, 'validation.phone.international'),
  message: optionalString,
});

// Instagram (username)
export const instagramSchema = z.object({
  username: z
    .string()
    .min(1, 'validation.required.username')
    .regex(/^[a-zA-Z0-9._]{1,30}$/, 'validation.instagram.username'),
});

// TikTok (username)
export const tiktokSchema = z.object({
  username: z
    .string()
    .min(1, 'validation.required.username')
    .regex(/^[a-zA-Z0-9._]{1,24}$/, 'validation.tiktok.username'),
});

// LinkedIn (username / slug)
export const linkedinSchema = z.object({
  username: z
    .string()
    .min(1, 'validation.required.profile')
    .regex(/^[a-zA-Z0-9-]{3,100}$/, 'validation.linkedin.username'),
});

// Dzen (username)
export const dzenSchema = z.object({
  username: z
    .string()
    .min(1, 'validation.required.channel')
    .regex(/^[a-zA-Z0-9._-]{1,60}$/, 'validation.dzen.username'),
});

// Boosty (username)
export const boostySchema = z.object({
  username: z
    .string()
    .min(1, 'validation.required.profile')
    .regex(/^[a-zA-Z0-9_-]{1,50}$/, 'validation.boosty.username'),
});

// WiFi
export const wifiSchema = z
  .object({
    ssid: z
      .string()
      .min(1, 'validation.required.network')
      .max(32, maxLength(32)),
    password: z.string(),
    encryption: z.enum(['WPA', 'WEP', 'nopass']),
    hidden: z.boolean().optional(),
  })
  .refine(
    (data) => {
      if (data.encryption !== 'nopass') {
        return data.password.length >= 1;
      }
      return true;
    },
    {
      message: 'validation.required.password',
      path: ['password'],
    }
  )
  .refine(
    (data) => {
      if (data.encryption !== 'nopass') {
        return data.password.length >= 4;
      }
      return true;
    },
    {
      message: 'validation.wifi.password.minimum',
      path: ['password'],
    }
  )
  .refine(
    (data) => {
      if (data.encryption !== 'nopass') {
        return data.password.length <= 63;
      }
      return true;
    },
    {
      message: maxLength(63),
      path: ['password'],
    }
  );

// Event
export const eventSchema = z
  .object({
    title: requiredString('eventTitle'),
    location: optionalString,
    startDate: z
      .string()
      .min(1, 'validation.required.startDate')
      .refine((val) => !Number.isNaN(Date.parse(val)), 'validation.date.start'),
    endDate: z
      .string()
      .optional()
      .or(z.literal(''))
      .refine(
        (val) => !val || !Number.isNaN(Date.parse(val)),
        'validation.date.end'
      ),
    description: optionalString,
  })
  .refine(
    (data) => {
      if (!data.endDate) return true;
      const start = Date.parse(data.startDate);
      const end = Date.parse(data.endDate);
      return start <= end;
    },
    {
      message: 'validation.date.order',
      path: ['endDate'],
    }
  );

// Bitcoin (BTC)
export const bitcoinSchema = z.object({
  address: z
    .string()
    .min(1, 'validation.required.walletAddress')
    .refine(
      (addr) =>
        /^(1|3)[a-km-zA-HJ-NP-Z1-9]{25,34}$/.test(addr) ||
        /^bc1[a-zA-HJ-NP-Z0-9]{25,62}$/.test(addr),
      'validation.bitcoin.address'
    ),
  amount: optionalString,
});

// Ethereum (ETH)
export const ethereumSchema = z.object({
  address: z
    .string()
    .min(1, 'validation.required.walletAddress')
    .refine(
      (addr) => /^0x[a-fA-F0-9]{40}$/.test(addr),
      'validation.ethereum.address'
    ),
  amount: optionalString,
});

// USDT (TRC-20, TRON network)
export const usdtSchema = z.object({
  address: z
    .string()
    .min(1, 'validation.required.walletAddress')
    .refine((addr) => /^T[a-zA-Z0-9]{33}$/.test(addr), 'validation.tron.trc20'),
  amount: optionalString,
});

// TON
export const tonSchema = z.object({
  address: z
    .string()
    .min(1, 'validation.required.walletAddress')
    .refine(
      (addr) => /^(UQ|EQ|0:)[a-zA-Z0-9_-]{46,48}$/.test(addr),
      'validation.ton.address'
    ),
  amount: optionalString,
  comment: optionalString,
});

// Solana (SOL)
export const solanaSchema = z.object({
  address: z
    .string()
    .min(1, 'validation.required.walletAddress')
    .refine(
      (addr) => /^[1-9A-HJ-NP-Za-km-z]{32,44}$/.test(addr),
      'validation.solana.address'
    ),
  amount: optionalString,
});

// TRON (TRX)
export const tronSchema = z.object({
  address: z
    .string()
    .min(1, 'validation.required.walletAddress')
    .refine(
      (addr) => /^T[a-zA-Z0-9]{33}$/.test(addr),
      'validation.tron.address'
    ),
  amount: optionalString,
});

// Litecoin (LTC)
export const litecoinSchema = z.object({
  address: z
    .string()
    .min(1, 'validation.required.walletAddress')
    .refine(
      (addr) =>
        /^(L|M)[a-km-zA-HJ-NP-Z1-9]{26,33}$/.test(addr) ||
        /^ltc1[a-zA-HJ-NP-Z0-9]{25,62}$/.test(addr),
      'validation.litecoin.address'
    ),
  amount: optionalString,
});

// BNB (BEP-20, EVM-compatible)
export const bnbSchema = z.object({
  address: z
    .string()
    .min(1, 'validation.required.walletAddress')
    .refine(
      (addr) => /^0x[a-fA-F0-9]{40}$/.test(addr),
      'validation.bnb.address'
    ),
  amount: optionalString,
});

// Cardano (ADA)
export const cardanoSchema = z.object({
  address: z
    .string()
    .min(1, 'validation.required.walletAddress')
    .refine(
      (addr) => /^addr1[a-z0-9]{50,110}$/.test(addr),
      'validation.cardano.address'
    ),
  amount: optionalString,
});

// XRP (Ripple)
export const xrpSchema = z.object({
  address: z
    .string()
    .min(1, 'validation.required.walletAddress')
    .refine(
      (addr) => /^r[1-9A-HJ-NP-Za-km-z]{24,34}$/.test(addr),
      'validation.xrp.address'
    ),
  amount: optionalString,
  tag: optionalString,
});

// USDC (ERC-20)
export const usdcSchema = z.object({
  address: z
    .string()
    .min(1, 'validation.required.walletAddress')
    .refine(
      (addr) => /^0x[a-fA-F0-9]{40}$/.test(addr),
      'validation.usdc.address'
    ),
  amount: optionalString,
});

// Map content components to schemas

export const contentSchemas = {
  url: urlSchema,
  text: textSchema,
  mail: mailSchema,
  phone: phoneSchema,
  sms: smsSchema,
  vcard: vcardSchema,
  geolocation: geolocationSchema,
  telegram: telegramSchema,
  whatsapp: whatsappSchema,
  instagram: instagramSchema,
  tiktok: tiktokSchema,
  linkedin: linkedinSchema,
  dzen: dzenSchema,
  boosty: boostySchema,
  max: maxSchema,
  vk: vkSchema,
  ok: okSchema,
  vkvideo: vkVideoSchema,
  rutube: rutubeSchema,
  youtube: youtubeSchema,
  wifi: wifiSchema,
  event: eventSchema,
  bitcoin: bitcoinSchema,
  ethereum: ethereumSchema,
  usdt: usdtSchema,
  ton: tonSchema,
  solana: solanaSchema,
  tron: tronSchema,
  litecoin: litecoinSchema,
  bnb: bnbSchema,
  cardano: cardanoSchema,
  xrp: xrpSchema,
  usdc: usdcSchema,
} as const;

export type ContentComponent = keyof typeof contentSchemas;

export {
  bitcoinSchema as bitcoinFieldSchema,
  bnbSchema as bnbFieldSchema,
  boostySchema as boostyFieldSchema,
  cardanoSchema as cardanoFieldSchema,
  dzenSchema as dzenFieldSchema,
  ethereumSchema as ethereumFieldSchema,
  eventSchema as eventFieldSchema,
  geolocationSchema as geolocationFieldSchema,
  instagramSchema as instagramFieldSchema,
  linkedinSchema as linkedinFieldSchema,
  litecoinSchema as litecoinFieldSchema,
  mailSchema as mailFieldSchema,
  maxSchema as maxFieldSchema,
  okSchema as okFieldSchema,
  phoneSchema as phoneFieldSchema,
  rutubeSchema as rutubeFieldSchema,
  smsSchema as smsFieldSchema,
  solanaSchema as solanaFieldSchema,
  telegramSchema as telegramFieldSchema,
  textSchema as textFieldSchema,
  tiktokSchema as tiktokFieldSchema,
  tonSchema as tonFieldSchema,
  tronSchema as tronFieldSchema,
  urlSchema as urlFieldSchema,
  usdcSchema as usdcFieldSchema,
  usdtSchema as usdtFieldSchema,
  vcardSchema as vcardFieldSchema,
  vkSchema as vkFieldSchema,
  vkVideoSchema as vkVideoFieldSchema,
  whatsappSchema as whatsappFieldSchema,
  wifiSchema as wifiFieldSchema,
  xrpSchema as xrpFieldSchema,
  youtubeSchema as youtubeFieldSchema,
};
