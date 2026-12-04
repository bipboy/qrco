// ============================================================================
// CONTENT TYPES
// ============================================================================

import type { CustomFinderPattern } from 'showcase/types/marker-editor';

// Content Data Interfaces
export interface UrlContent {
  url: string;
}

export interface TextContent {
  text: string;
}

export interface MailContent {
  email: string;
  subject?: string;
  body?: string;
}

export interface PhoneContent {
  phone: string;
}

export interface SmsContent {
  phone: string;
  message?: string;
}

export interface VCardContent {
  firstName: string;
  lastName: string;
  organization?: string;
  phone?: string;
  email?: string;
  url?: string;
  address?: string;
}

export interface GeolocationContent {
  latitude: string;
  longitude: string;
}

export interface TelegramContent {
  username: string;
}

export interface WhatsAppContent {
  phone: string;
  message?: string;
}

export interface InstagramContent {
  username: string;
}

export interface TikTokContent {
  username: string;
}

export interface LinkedInContent {
  username: string;
}

export interface DzenContent {
  username: string;
}

export interface BoostyContent {
  username: string;
}

export interface MaxContent {
  username: string;
}

export interface VkContent {
  url: string;
}

export interface OkContent {
  url: string;
}

export interface VkVideoContent {
  url: string;
}

export interface RutubeContent {
  url: string;
}

export interface YouTubeContent {
  url: string;
}

export interface WifiContent {
  ssid: string;
  password: string;
  encryption: 'WPA' | 'WEP' | 'nopass';
  hidden?: boolean;
}

export interface EventContent {
  title: string;
  location?: string;
  startDate: string;
  endDate: string;
  description?: string;
}

export interface BitcoinContent {
  address: string;
  amount?: string;
}

export interface EthereumContent {
  address: string;
  amount?: string;
}

export interface UsdtContent {
  address: string;
  amount?: string;
}

export interface TonContent {
  address: string;
  amount?: string;
  comment?: string;
}

export interface SolanaContent {
  address: string;
  amount?: string;
}

export interface TronContent {
  address: string;
  amount?: string;
}

export interface BnbContent {
  address: string;
  amount?: string;
}

export interface CardanoContent {
  address: string;
  amount?: string;
}

export interface XrpContent {
  address: string;
  amount?: string;
  tag?: string;
}

export interface UsdcContent {
  address: string;
  amount?: string;
}

export interface LitecoinContent {
  address: string;
  amount?: string;
}

export type ContentData =
  | UrlContent
  | TextContent
  | MailContent
  | PhoneContent
  | SmsContent
  | VCardContent
  | GeolocationContent
  | TelegramContent
  | WhatsAppContent
  | InstagramContent
  | TikTokContent
  | LinkedInContent
  | DzenContent
  | BoostyContent
  | MaxContent
  | VkContent
  | OkContent
  | VkVideoContent
  | RutubeContent
  | YouTubeContent
  | WifiContent
  | EventContent
  | BitcoinContent
  | EthereumContent
  | UsdtContent
  | TonContent
  | SolanaContent
  | TronContent
  | BnbContent
  | CardanoContent
  | XrpContent
  | UsdcContent
  | LitecoinContent;

// ============================================================================
// CONTENT COMPONENT INTERFACES
// ============================================================================

export interface ContentValidationResult {
  isValid: boolean;
  errors: Record<string, string> | null;
}

export interface ContentComponentArgs<T extends ContentData> {
  data: T;
  onChange: (data: T) => void;
  onValidationChange?: (result: ContentValidationResult) => void;
  forceValidation?: boolean;
  externalErrors?: Record<string, string> | null;
}

// Content List Item
export interface ContentListItem {
  id: string;
  title: string;
  icon: string;
  component: string;
}

export const contentList: ContentListItem[] = [
  {
    id: '1',
    title: 'content.type.url',
    icon: 'link',
    component: 'url',
  },
  {
    id: '2',
    title: 'content.type.text',
    icon: 'text',
    component: 'text',
  },
  {
    id: '3',
    title: 'content.type.mail',
    icon: 'mail',
    component: 'mail',
  },
  {
    id: '4',
    title: 'content.type.phone',
    icon: 'phone',
    component: 'phone',
  },
  {
    id: '5',
    title: 'content.type.sms',
    icon: 'sms',
    component: 'sms',
  },
  {
    id: '6',
    title: 'content.type.vcard',
    icon: 'vcard',
    component: 'vcard',
  },
  {
    id: '7',
    title: 'content.type.geolocation',
    icon: 'geolocation',
    component: 'geolocation',
  },
  {
    id: '8',
    title: 'content.type.telegram',
    icon: 'telegram',
    component: 'telegram',
  },
  {
    id: '24',
    title: 'content.type.whatsapp',
    icon: 'whatsapp',
    component: 'whatsapp',
  },
  {
    id: '25',
    title: 'content.type.instagram',
    icon: 'instagram',
    component: 'instagram',
  },
  {
    id: '26',
    title: 'content.type.tiktok',
    icon: 'tiktok',
    component: 'tiktok',
  },
  {
    id: '27',
    title: 'content.type.linkedin',
    icon: 'linkedin',
    component: 'linkedin',
  },
  {
    id: '9',
    title: 'content.type.max',
    icon: 'max',
    component: 'max',
  },
  {
    id: '10',
    title: 'content.type.vk',
    icon: 'vk',
    component: 'vk',
  },
  {
    id: '11',
    title: 'content.type.ok',
    icon: 'ok',
    component: 'ok',
  },
  {
    id: '12',
    title: 'content.type.vkvideo',
    icon: 'vkvideo',
    component: 'vkvideo',
  },
  {
    id: '13',
    title: 'content.type.rutube',
    icon: 'rutube',
    component: 'rutube',
  },
  {
    id: '17',
    title: 'content.type.youtube',
    icon: 'youtube',
    component: 'youtube',
  },
  {
    id: '28',
    title: 'content.type.dzen',
    icon: 'dzen',
    component: 'dzen',
  },
  {
    id: '29',
    title: 'content.type.boosty',
    icon: 'boosty',
    component: 'boosty',
  },
  {
    id: '14',
    title: 'content.type.wifi',
    icon: 'wifi',
    component: 'wifi',
  },
  {
    id: '15',
    title: 'content.type.event',
    icon: 'event',
    component: 'event',
  },
  {
    id: '16',
    title: 'content.type.bitcoin',
    icon: 'crypto',
    component: 'bitcoin',
  },
  {
    id: '18',
    title: 'content.type.ethereum',
    icon: 'crypto',
    component: 'ethereum',
  },
  {
    id: '19',
    title: 'content.type.usdt',
    icon: 'crypto',
    component: 'usdt',
  },
  {
    id: '30',
    title: 'content.type.usdc',
    icon: 'crypto',
    component: 'usdc',
  },
  {
    id: '20',
    title: 'content.type.ton',
    icon: 'crypto',
    component: 'ton',
  },
  {
    id: '21',
    title: 'content.type.solana',
    icon: 'crypto',
    component: 'solana',
  },
  {
    id: '22',
    title: 'content.type.tron',
    icon: 'crypto',
    component: 'tron',
  },
  {
    id: '23',
    title: 'content.type.litecoin',
    icon: 'crypto',
    component: 'litecoin',
  },
  {
    id: '31',
    title: 'content.type.bnb',
    icon: 'crypto',
    component: 'bnb',
  },
  {
    id: '32',
    title: 'content.type.cardano',
    icon: 'crypto',
    component: 'cardano',
  },
  {
    id: '33',
    title: 'content.type.xrp',
    icon: 'crypto',
    component: 'xrp',
  },
];

// IDs to exclude from the dropdown (kept as separate config so buttons can be custom)
export const EXCLUDED_FROM_SELECT_IDS: string[] = [
  '1',
  '2',
  '3',
  '4',
  '5',
  '6',
  '14',
  '15',
];

// ============================================================================
// QR SETTINGS TYPES
// ============================================================================

// Finder Shape Enum
// Finder pattern shapes. Basic geometries (0-7), then RoundedSquare
// corner-radii presets (8-21). Radii live in the Rust core (source of truth);
// the value is passed straight to setFinderShape - no front-end radii map.
export enum FinderShape {
  Square = 0,
  Circle = 1,
  RoundedSquare = 2,
  Octagon = 3, // 8 sides
  Heptagon = 4, // 7 sides
  Hexagon = 5, // 6 sides
  Pentagon = 6, // 5 sides
  Rhombus = 7, // 4 sides (diamond)
  // RoundedSquare variants with custom corner radii
  LeafDiagonalTRBL = 8, // (0, 20, 0, 20) - diagonal TR+BL rounded
  LeafDiagonalTLBR = 9, // (20, 0, 20, 0) - diagonal TL+BR rounded
  TicketTop = 10, // (20, 20, 0, 0) - top rounded
  TicketBottom = 11, // (0, 0, 20, 20) - bottom rounded
  TicketLeft = 12, // (20, 0, 0, 20) - left side rounded
  TicketRight = 13, // (0, 20, 20, 0) - right side rounded
  DropTL = 14, // (0, 20, 20, 20) - sharp TL corner
  DropTR = 15, // (20, 0, 20, 20) - sharp TR corner
  DropBR = 16, // (20, 20, 0, 20) - sharp BR corner
  DropBL = 17, // (20, 20, 20, 0) - sharp BL corner
  // Single rounded corner (rest sharp) - radii defined in the Rust core
  // (no FINDER_SHAPE_CORNER_RADII entry; selected directly via setFinderShape).
  CornerTL = 18, // only top-left rounded
  CornerTR = 19, // only top-right rounded
  CornerBR = 20, // only bottom-right rounded
  CornerBL = 21, // only bottom-left rounded
  Squircle = 22, // superellipse (smooth continuous-corner square)
}

export const FINDER_SHAPE_LABELS: Record<FinderShape, string> = {
  [FinderShape.Square]: 'shape.finder.square',
  [FinderShape.Circle]: 'shape.finder.circle',
  [FinderShape.RoundedSquare]: 'shape.finder.roundedSquare',
  [FinderShape.Octagon]: 'shape.finder.octagon',
  [FinderShape.Heptagon]: 'shape.finder.heptagon',
  [FinderShape.Hexagon]: 'shape.finder.hexagon',
  [FinderShape.Pentagon]: 'shape.finder.pentagon',
  [FinderShape.Rhombus]: 'shape.finder.rhombus',
  [FinderShape.LeafDiagonalTRBL]: 'shape.finder.leafDiagonalTRBL',
  [FinderShape.LeafDiagonalTLBR]: 'shape.finder.leafDiagonalTLBR',
  [FinderShape.TicketTop]: 'shape.finder.ticketTop',
  [FinderShape.TicketBottom]: 'shape.finder.ticketBottom',
  [FinderShape.TicketLeft]: 'shape.finder.ticketLeft',
  [FinderShape.TicketRight]: 'shape.finder.ticketRight',
  [FinderShape.DropTL]: 'shape.finder.dropTL',
  [FinderShape.DropTR]: 'shape.finder.dropTR',
  [FinderShape.DropBR]: 'shape.finder.dropBR',
  [FinderShape.DropBL]: 'shape.finder.dropBL',
  [FinderShape.CornerTL]: 'shape.finder.cornerTL',
  [FinderShape.CornerTR]: 'shape.finder.cornerTR',
  [FinderShape.CornerBR]: 'shape.finder.cornerBR',
  [FinderShape.CornerBL]: 'shape.finder.cornerBL',
  [FinderShape.Squircle]: 'shape.finder.squircle',
};

// Module Shape Enum
// Grouped by type: Squares (0-4), Circles (5-6), Drops (7-10), Polygons (11-16)
export enum ModuleShape {
  // Squares
  Square = 0,
  SquareOrphans = 1,
  RoundedSquare = 2,
  RoundedSquareHBar = 3,
  RoundedSquareVBar = 4,
  // Circles
  Circle = 5,
  CircleOrphans = 6,
  // Drops
  DropOrphans = 7,
  DropChaosOrphans = 8,
  DropRainLeftOrphans = 9,
  DropRainRightOrphans = 10,
  // Polygons
  OctagonOrphans = 11,
  PentagonOrphans = 12,
  HeptagonOrphans = 13,
  StarOrphans = 14,
  RhombusOrphans = 15,
  HexagonOrphans = 16,
  // Squircles (soft superellipse)
  Squircle = 17,
  SquircleOrphans = 18,
  // Connected premium style
  Classy = 19,
  // Decorative figures
  HeartOrphans = 20,
  CrossOrphans = 21,
  TriangleOrphans = 22,
  SparkleOrphans = 23,
  // Connected fluid
  Fluid = 24,
}

export const MODULE_SHAPE_LABELS: Record<ModuleShape, string> = {
  [ModuleShape.Square]: 'shape.module.square',
  [ModuleShape.SquareOrphans]: 'shape.module.squareOrphans',
  [ModuleShape.RoundedSquare]: 'shape.module.roundedSquare',
  [ModuleShape.RoundedSquareHBar]: 'shape.module.roundedSquareHBar',
  [ModuleShape.RoundedSquareVBar]: 'shape.module.roundedSquareVBar',
  [ModuleShape.Circle]: 'shape.module.circle',
  [ModuleShape.CircleOrphans]: 'shape.module.circleOrphans',
  [ModuleShape.DropOrphans]: 'shape.module.dropOrphans',
  [ModuleShape.DropChaosOrphans]: 'shape.module.dropChaosOrphans',
  [ModuleShape.DropRainLeftOrphans]: 'shape.module.dropRainLeftOrphans',
  [ModuleShape.DropRainRightOrphans]: 'shape.module.dropRainRightOrphans',
  [ModuleShape.OctagonOrphans]: 'shape.module.octagonOrphans',
  [ModuleShape.PentagonOrphans]: 'shape.module.pentagonOrphans',
  [ModuleShape.HeptagonOrphans]: 'shape.module.heptagonOrphans',
  [ModuleShape.StarOrphans]: 'shape.module.starOrphans',
  [ModuleShape.RhombusOrphans]: 'shape.module.rhombusOrphans',
  [ModuleShape.HexagonOrphans]: 'shape.module.hexagonOrphans',
  [ModuleShape.Squircle]: 'shape.module.squircle',
  [ModuleShape.SquircleOrphans]: 'shape.module.squircleOrphans',
  [ModuleShape.Classy]: 'shape.module.classy',
  [ModuleShape.HeartOrphans]: 'shape.module.heartOrphans',
  [ModuleShape.CrossOrphans]: 'shape.module.crossOrphans',
  [ModuleShape.TriangleOrphans]: 'shape.module.triangleOrphans',
  [ModuleShape.SparkleOrphans]: 'shape.module.sparkleOrphans',
  [ModuleShape.Fluid]: 'shape.module.fluid',
};

// Default background color values
export const DEFAULT_BG_COLOR_HEX = '#ffffff';
export const DEFAULT_BG_COLOR_OKLCH = 'oklch(100% 0 0 / 1)';
export const DEFAULT_BG_LIGHTNESS = 100;
export const DEFAULT_BG_CHROMA = 0;
export const DEFAULT_BG_HUE = 0;

// Default module color values
export const DEFAULT_MODULE_COLOR_HEX = '#000000';
export const DEFAULT_MODULE_COLOR_OKLCH = 'oklch(0% 0 0 / 1)';

// Default gradient color values
// red in oklch
export const DEFAULT_GRADIENT_COLOR1_OKLCH = 'oklch(60% 40 0 / 1)';
export const DEFAULT_GRADIENT_COLOR1_HEX = '#cc3333';
// blue in oklch
export const DEFAULT_GRADIENT_COLOR2_OKLCH = 'oklch(70% 0.4 250 / 1)';
export const DEFAULT_GRADIENT_COLOR2_HEX = '#3366cc';
// green in oklch
export const DEFAULT_GRADIENT_COLOR3_OKLCH = 'oklch(40% 20 120 / 1)';
export const DEFAULT_GRADIENT_COLOR3_HEX = '#336633';

// Default finder color values
export const DEFAULT_FINDER_COLOR_OKLCH = 'oklch(0% 0 0 / 1)';
export const DEFAULT_FINDER_COLOR_HEX = '#000000';

// QR Code Generation Settings
export interface QrGenerationSettings {
  ecc: number; // 0-3 (Low, Medium, Quartile, High)
  minVersion: number; // 1-40
  maxVersion: number; // 1-40
  mask: number | null; // 0-7 or null for auto
  boostEcc: boolean;
}

// Rendering Settings
export interface QrRenderSettings {
  size: number;
  border: number; // 0-3
  format: number; // 0-4 (PNG, JPEG, WebP, AVIF, TIFF)
}

// Background Settings
export interface QrBackgroundSettings {
  color: string; // oklch color
}

// Module Settings
export interface QrModuleSettings {
  shape: number; // 0-24 (ModuleShape enum)
  cornerRadius: number;
  color: string; // oklch color
}

// Finder Pattern Settings
// TODO(finder-split): future "pro" feature - independent shapes for the outer
// frame and the inner ball (pupil), like qr-code-styling. Today `shape` drives
// both halves (outer/inner colors are already separate). Plan: add an optional
// `innerShape` here (and per-position below), passed through to the WASM
// setFinderShape path; geometry split happens in the Rust core.
export interface QrFinderSettings {
  shape: number; // 0-7 (FinderShape enum)
  useCustomColor: boolean;
  outerColor: string; // oklch color
  innerColor: string; // oklch color
  /**
   * Custom SVG-derived finder eye (from the marker editor). When set, it
   * overrides `shape` on all three corners at render time. `null` = use the
   * built-in shape. TODO(marker-per-corner): per-position custom eyes.
   */
  custom?: CustomFinderPattern | null;
}

// Individual Finder Pattern Settings
// TODO(finder-split): when frame/ball shapes become independent, each position
// below gains an optional `innerShape: number | null` (null = inherit the
// position's `shape`), mirroring the global QrFinderSettings split above.
//
// `custom` makes a saved marker a first-class per-position finder option: when
// set it overrides `shape` for that corner exactly as the global
// `QrFinderSettings.custom` overrides the global shape. `null` = use `shape`.
export interface QrFinderPositionSettings {
  shape: number | null;
  outerColor: string | null;
  innerColor: string | null;
  custom?: CustomFinderPattern | null;
}

export interface QrIndividualFinderSettings {
  /**
   * When true, each finder pattern uses its own per-position `shape`/`custom`
   * (TL/TR/BL pickers). When false, the global finder drives all three and
   * per-position values are kept at `null` (inherit).
   */
  enabled: boolean;
  topLeft: QrFinderPositionSettings;
  topRight: QrFinderPositionSettings;
  bottomLeft: QrFinderPositionSettings;
}

// Gradient Settings
export interface QrGradientSettings {
  type: 'none' | 'linear' | 'radial' | 'sweep';
  color1: string; // oklch color
  color2: string; // oklch color
  color3: string; // oklch color
  useColor3: boolean;
  radius?: number;
  /** Radial gradient ratio in percent (10–800). 100% = circle, <100 = compressed, >100 = expanded */
  radialRatio: number;
  startAngle?: number;
  endAngle?: number;
}

// Center Image File Info
export interface CenterImageFileInfo {
  blob: Blob;
  name: string;
  size: number;
}

// Center Image Settings
export interface QrCenterImageSettings {
  image: CenterImageFileInfo | null;
  sizePercent: number; // 20-30
  borderWidth: number; // 0-12 pixels (0 = disabled)
}

// Complete QR Settings
export interface QrSettings {
  generation: QrGenerationSettings;
  render: QrRenderSettings;
  background: QrBackgroundSettings;
  module: QrModuleSettings;
  finder: QrFinderSettings;
  individualFinders: QrIndividualFinderSettings;
  gradient: QrGradientSettings;
  centerImage: QrCenterImageSettings;
}

// QR Code Info
export interface QrCodeInfo {
  version: number;
  size: number;
  ecc: string;
  mask: number;
  fileSize: number;
}

// Default settings
export const DEFAULT_QR_SETTINGS: QrSettings = {
  generation: {
    ecc: 1, // Medium
    minVersion: 1,
    maxVersion: 40,
    mask: null, // auto
    boostEcc: true,
  },
  render: {
    size: 1024,
    border: 2,
    format: 0, // PNG
  },
  background: {
    color: DEFAULT_BG_COLOR_OKLCH,
  },
  module: {
    shape: 0,
    cornerRadius: 14,
    color: DEFAULT_MODULE_COLOR_OKLCH,
  },
  finder: {
    shape: 0, // Square
    useCustomColor: false,
    outerColor: DEFAULT_FINDER_COLOR_OKLCH,
    innerColor: DEFAULT_FINDER_COLOR_OKLCH,
    custom: null,
  },
  individualFinders: {
    enabled: false,
    topLeft: {
      shape: null,
      outerColor: null,
      innerColor: null,
      custom: null,
    },
    topRight: {
      shape: null,
      outerColor: null,
      innerColor: null,
      custom: null,
    },
    bottomLeft: {
      shape: null,
      outerColor: null,
      innerColor: null,
      custom: null,
    },
  },
  gradient: {
    type: 'none',
    color1: DEFAULT_GRADIENT_COLOR1_OKLCH,
    color2: DEFAULT_GRADIENT_COLOR2_OKLCH,
    color3: DEFAULT_GRADIENT_COLOR3_OKLCH,
    useColor3: false,
    radius: 256,
    radialRatio: 100,
    startAngle: 0,
    endAngle: 6.28,
  },
  centerImage: {
    image: null,
    sizePercent: 25,
    borderWidth: 4,
  },
};
