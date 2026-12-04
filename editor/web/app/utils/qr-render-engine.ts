import { converter, formatHex8 } from 'culori';
import type { CustomFinderPattern } from '../types/marker-editor';
import type { QrCodeInfo, QrSettings } from '../types/qr-editor';
import {
  DEFAULT_BG_COLOR_HEX,
  DEFAULT_FINDER_COLOR_HEX,
  DEFAULT_GRADIENT_COLOR1_HEX,
  DEFAULT_GRADIENT_COLOR2_HEX,
  DEFAULT_GRADIENT_COLOR3_HEX,
  DEFAULT_MODULE_COLOR_HEX,
  FinderShape,
} from '../types/qr-editor';
import type { QrWasmModule } from './qr-wasm';

/**
 * Stateless QR render engine.
 *
 * This is the rendering side-effect lifted out of the `QrDisplay` component so
 * it no longer depends on a mounted editor screen or the editor state machine.
 * It takes explicit inputs - the resolved WASM namespace, a `QrSettings`
 * object, the encoded text and (optionally) raw logo bytes - and returns
 * pixels or an encoded blob. Callers pass the settings explicitly without
 * coupling rendering to the editor state machine.
 */

export const DOWNLOAD_FORMATS = [
  { id: 0, label: 'PNG', extension: 'png', mime: 'image/png', isSvg: false },
  { id: 1, label: 'JPEG', extension: 'jpg', mime: 'image/jpeg', isSvg: false },
  { id: 2, label: 'WebP', extension: 'webp', mime: 'image/webp', isSvg: false },
  { id: 3, label: 'AVIF', extension: 'avif', mime: 'image/avif', isSvg: false },
  { id: 4, label: 'TIFF', extension: 'tiff', mime: 'image/tiff', isSvg: false },
  { id: 5, label: 'SVG', extension: 'svg', mime: 'image/svg+xml', isSvg: true },
] as const;

export type DownloadFormat = (typeof DOWNLOAD_FORMATS)[number];

const ECC_NAMES = ['Low', 'Medium', 'Quartile', 'High'];

const oklchToHex = (oklchColor: string, fallbackColor: string): string =>
  formatHex8(converter('oklch')(oklchColor)) || fallbackColor;

/** Inputs shared by every render entrypoint. */
export interface RenderInput {
  wasm: QrWasmModule;
  settings: QrSettings;
  text: string;
  /**
   * Optional custom (SVG-derived) finder eye. When set, it overrides the
   * finder shape on all three corners via `setFinderCustom`. Opt-in: callers
   * that omit it keep the existing shape-driven behavior. Used by the marker
   * editor's background validation; the main editor wires this separately.
   */
  finderCustom?: CustomFinderPattern | null;
}

// ── Renderer configuration helpers ────────────────────────────────────

// biome-ignore lint/suspicious/noExplicitAny: wasm-bindgen renderer instance
type Renderer = any;

function applyBackground(
  wasm: QrWasmModule,
  renderer: Renderer,
  bgColor: string
): void {
  const bgHex = oklchToHex(bgColor, DEFAULT_BG_COLOR_HEX);
  renderer.setBackground(wasm.ColorStop.fromHex(bgHex));
}

function applyModule(
  wasm: QrWasmModule,
  renderer: Renderer,
  settings: { shape: number; cornerRadius: number; color: string }
): string {
  renderer.setModuleShape(settings.shape);
  renderer.setModuleCornerRadius(settings.cornerRadius);
  const moduleHex = oklchToHex(settings.color, DEFAULT_MODULE_COLOR_HEX);
  renderer.setModuleColor(wasm.ColorStop.fromHex(moduleHex));
  return moduleHex;
}

function applyFinder(
  wasm: QrWasmModule,
  renderer: Renderer,
  finder: {
    shape: number;
    useCustomColor: boolean;
    outerColor: string;
    innerColor: string;
  },
  gradientType: string,
  moduleHex: string
): void {
  renderer.setFinderShape(finder.shape);

  if (finder.useCustomColor) {
    const outerHex = oklchToHex(finder.outerColor, DEFAULT_FINDER_COLOR_HEX);
    const innerHex = oklchToHex(finder.innerColor, DEFAULT_FINDER_COLOR_HEX);
    renderer.setFinderColor(wasm.ColorStop.fromHex(outerHex));
    renderer.setFinderInnerColor(wasm.ColorStop.fromHex(innerHex));
  } else if (gradientType === 'none') {
    renderer.setFinderColor(wasm.ColorStop.fromHex(moduleHex));
    renderer.setFinderInnerColor(wasm.ColorStop.fromHex(moduleHex));
  }
}

function applyIndividualFinder(
  wasm: QrWasmModule,
  renderer: Renderer,
  position: 'TopLeft' | 'TopRight' | 'BottomLeft',
  config: {
    shape: number | null;
    outerColor: string | null;
    innerColor: string | null;
    custom?: CustomFinderPattern | null;
  }
): void {
  // A per-position custom marker is just another finder option: when present
  // it overrides this corner's shape, exactly as the global custom overrides
  // the global shape. Each render uses a fresh renderer, so not calling the
  // custom setter leaves the corner on its built-in shape.
  if (
    config.custom &&
    (config.custom.frame.length > 0 || config.custom.eye.length > 0)
  ) {
    renderer[`set${position}FinderCustom`](config.custom);
  } else if (config.shape !== null) {
    renderer[`set${position}FinderShape`](config.shape);
  }
  if (config.outerColor) {
    renderer[`set${position}FinderColor`](
      wasm.ColorStop.fromHex(config.outerColor)
    );
  }
  if (config.innerColor) {
    renderer[`set${position}FinderInnerColor`](
      wasm.ColorStop.fromHex(config.innerColor)
    );
  }
}

function applyGradient(
  wasm: QrWasmModule,
  renderer: Renderer,
  gradient: QrSettings['gradient'],
  renderSize: number
): void {
  if (gradient.type === 'none') {
    renderer.clearGradient();
    return;
  }

  const color1Hex = oklchToHex(gradient.color1, DEFAULT_GRADIENT_COLOR1_HEX);
  const color2Hex = oklchToHex(gradient.color2, DEFAULT_GRADIENT_COLOR2_HEX);
  const color3Hex = oklchToHex(gradient.color3, DEFAULT_GRADIENT_COLOR3_HEX);

  const color1 = wasm.ColorStop.fromHex(color1Hex);
  const color2 = wasm.ColorStop.fromHex(color2Hex);
  const color3 = wasm.ColorStop.fromHex(color3Hex);
  const colors = gradient.useColor3
    ? [color1, color2, color3]
    : [color1, color2];

  // biome-ignore lint/suspicious/noImplicitAnyLet: ignore
  let gradientConfig;
  if (gradient.type === 'linear') {
    gradientConfig = wasm.GradientConfig.linear(
      colors,
      gradient.startAngle || 0
    );
  } else if (gradient.type === 'radial') {
    const baseRadius = renderSize / 2;
    const ratio = gradient.radialRatio ?? 100;
    gradientConfig = wasm.GradientConfig.radial(
      colors,
      baseRadius * (ratio / 100)
    );
  } else if (gradient.type === 'sweep') {
    gradientConfig = wasm.GradientConfig.sweep(
      colors,
      gradient.startAngle || 0,
      gradient.endAngle || 6.28
    );
  }

  if (gradientConfig) {
    renderer.setGradient(gradientConfig);
  }
}

async function applyCenterImage(
  renderer: Renderer,
  centerImage: QrSettings['centerImage']
): Promise<void> {
  if (!centerImage.image) return;

  try {
    const bytes = new Uint8Array(await centerImage.image.blob.arrayBuffer());
    renderer.setCenterImage(bytes, centerImage.sizePercent);
    if ((centerImage.borderWidth ?? 0) > 0) {
      renderer.setCenterImageBorder(centerImage.borderWidth);
    }
  } catch (err) {
    console.warn('Failed to set center image:', err);
  }
}

/** Renderer context handed to the body of `withRenderer`. */
interface RendererCtx {
  wasm: QrWasmModule;
  // biome-ignore lint/suspicious/noExplicitAny: wasm-bindgen QrCode instance
  qr: any;
  renderer: Renderer;
  size: number;
}

/**
 * Build a fully configured `QrRenderer`, run `fn` with it, and free all WASM
 * objects afterwards. Centralizes encode → configure → cleanup so both the
 * pixel and blob entrypoints stay in sync.
 */
async function withRenderer<T>(
  input: RenderInput,
  fn: (ctx: RendererCtx) => Promise<T>
): Promise<T> {
  const { wasm, settings, text } = input;
  if (!text) {
    throw new Error('qr.error.noData');
  }

  const {
    generation,
    render,
    background,
    module: mod,
    finder,
    individualFinders,
    gradient,
  } = settings;

  const minVer = new wasm.Version(generation.minVersion);
  const maxVer = new wasm.Version(generation.maxVersion);
  const maskOpt =
    generation.mask === null ? null : new wasm.Mask(generation.mask);

  // biome-ignore lint/suspicious/noExplicitAny: wasm-bindgen instances
  let qr: any = null;
  let renderer: Renderer = null;

  try {
    qr = wasm.encodeAdvanced(
      text,
      generation.ecc,
      minVer,
      maxVer,
      maskOpt,
      generation.boostEcc
    );
    renderer = new wasm.QrRenderer(qr, render.size, render.size);
    renderer.setBorder(render.border);

    applyBackground(wasm, renderer, background.color);
    const moduleHex = applyModule(wasm, renderer, mod);
    applyFinder(wasm, renderer, finder, gradient.type, moduleHex);

    if (individualFinders.enabled) {
      applyIndividualFinder(
        wasm,
        renderer,
        'TopLeft',
        individualFinders.topLeft
      );
      applyIndividualFinder(
        wasm,
        renderer,
        'TopRight',
        individualFinders.topRight
      );
      applyIndividualFinder(
        wasm,
        renderer,
        'BottomLeft',
        individualFinders.bottomLeft
      );
    }

    applyGradient(wasm, renderer, gradient, render.size);
    await applyCenterImage(renderer, settings.centerImage);

    // Custom finder eye. Precedence:
    //   1) `input.finderCustom` - the validation harness forcing all three
    //      corners (worst-case scannability probe);
    //   2) the global `settings.finder.custom` - but only when per-position
    //      mode is OFF (when ON, each corner's own `custom` is applied inside
    //      `applyIndividualFinder`, so a global override would fight it).
    // Per-corner customs are handled above; this only covers the all-three
    // scopes. Applied after shapes so it overrides them on the chosen corners.
    const globalCustom =
      input.finderCustom ??
      (individualFinders.enabled ? null : (settings.finder.custom ?? null));
    if (
      globalCustom &&
      (globalCustom.frame.length > 0 || globalCustom.eye.length > 0)
    ) {
      renderer.setFinderCustom(globalCustom);
    }

    return await fn({ wasm, qr, renderer, size: render.size });
  } finally {
    freeQuietly(minVer);
    freeQuietly(maxVer);
    freeQuietly(maskOpt);
    freeQuietly(renderer);
    freeQuietly(qr);
  }
}

// biome-ignore lint/suspicious/noExplicitAny: best-effort free of wasm objects
function freeQuietly(obj: any): void {
  try {
    obj?.free?.();
  } catch {
    /* already freed */
  }
}

/**
 * Render the QR to raw RGBA pixels (GPU only, no format encoding). Used for
 * scannability checks and off-thread encoding of heavy formats.
 */
export async function renderToPixels(input: RenderInput): Promise<{
  pixels: ArrayBuffer;
  width: number;
  height: number;
}> {
  return withRenderer(input, async ({ renderer, size }) => {
    const pixels: Uint8Array = await renderer.renderToPixels();
    return {
      pixels: pixels.buffer as ArrayBuffer,
      width: size,
      height: size,
    };
  });
}

// ── Scannability validation ───────────────────────────────────────────

/** A single advisory from the detector-backed validator (camelCase, mirrors
 *  `qrco_validator::Warning`). */
export interface QrValidationWarning {
  kind:
    | 'notScannable'
    | 'payloadMismatch'
    | 'lowContrast'
    | 'eccNearlyExhausted'
    | 'logoExceedsEccBudget'
    | 'riskyFinderShape';
  ratio?: number;
  headroom?: number;
  logoArea?: number;
  eccBudget?: number;
  risk?: number;
}

/** Validation report mirroring `qrco_validator::ValidationReport`. */
export interface QrValidationReport {
  scannable: boolean;
  decodedMatches: boolean;
  /** The decoded payload text, when it decoded and was valid UTF-8. */
  decodedText?: string;
  version?: number;
  ecc?: 'Low' | 'Medium' | 'Quartile' | 'High';
  contrast: number;
  eccHeadroom?: number;
  logoCoverage?: number;
  warnings: QrValidationWarning[];
}

/** WASM surface used here. `validatePixels` returns the report as a JS object
 *  (typed `any` by wasm-bindgen), narrowed to [`QrValidationReport`] here. */

/**
 * How far each finder shape strays from a plain square (0 = square, 1 =
 * extreme). The validator turns a high value into a `riskyFinderShape` warning.
 * Sharp, low-vertex shapes distort the finder's 1:1:3:1:1 signature the most.
 */
const FINDER_SHAPE_RISK: Record<number, number> = {
  [FinderShape.Square]: 0.0,
  [FinderShape.RoundedSquare]: 0.1,
  [FinderShape.Squircle]: 0.1,
  [FinderShape.Circle]: 0.2,
  [FinderShape.Octagon]: 0.25,
  [FinderShape.Heptagon]: 0.3,
  [FinderShape.Hexagon]: 0.35,
  [FinderShape.Pentagon]: 0.45,
  [FinderShape.Rhombus]: 0.65,
  [FinderShape.LeafDiagonalTRBL]: 0.15,
  [FinderShape.LeafDiagonalTLBR]: 0.15,
  [FinderShape.TicketTop]: 0.15,
  [FinderShape.TicketBottom]: 0.15,
  [FinderShape.TicketLeft]: 0.15,
  [FinderShape.TicketRight]: 0.15,
  [FinderShape.DropTL]: 0.15,
  [FinderShape.DropTR]: 0.15,
  [FinderShape.DropBR]: 0.15,
  [FinderShape.DropBL]: 0.15,
  [FinderShape.CornerTL]: 0.1,
  [FinderShape.CornerTR]: 0.1,
  [FinderShape.CornerBR]: 0.1,
  [FinderShape.CornerBL]: 0.1,
};

/** Risk of the riskiest active finder shape (global or per-position). */
function finderShapeRisk(settings: QrSettings): number {
  const shapes: number[] = [];
  const ind = settings.individualFinders;
  if (ind.enabled) {
    for (const pos of [ind.topLeft, ind.topRight, ind.bottomLeft]) {
      shapes.push(pos.shape ?? settings.finder.shape);
    }
  } else {
    shapes.push(settings.finder.shape);
  }
  return Math.max(...shapes.map((s) => FINDER_SHAPE_RISK[s] ?? 0));
}

/** Build the `DesignMeta` the validator consumes from editor settings. */
function buildDesignMeta(settings: QrSettings): {
  finderShapeRisk: number;
  logoFraction?: number;
} {
  const hasLogo = settings.centerImage.image != null;
  const design: { finderShapeRisk: number; logoFraction?: number } = {
    finderShapeRisk: finderShapeRisk(settings),
  };
  if (hasLogo) {
    // `sizePercent` is the logo side as a percentage of the symbol side.
    design.logoFraction = settings.centerImage.sizePercent / 100;
  }
  return design;
}

/**
 * Render the styled QR and report whether it actually scans, with quality
 * metrics and design-risk warnings - the editor's live scannability feedback.
 * Runs the same GPU render as the preview, then the detector-backed validator
 * over the resulting pixels.
 */
export async function validateRender(
  input: RenderInput
): Promise<QrValidationReport> {
  const { pixels, width, height } = await renderToPixels(input);
  const design = buildDesignMeta(input.settings);
  return input.wasm.validatePixels(
    new Uint8Array(pixels),
    width,
    height,
    input.text,
    design
  ) as QrValidationReport;
}

/** Translation key for a validation warning. */
export function describeWarning(warning: QrValidationWarning): string {
  switch (warning.kind) {
    case 'notScannable':
      return 'qr.warning.notScannable';
    case 'payloadMismatch':
      return 'qr.warning.payloadMismatch';
    case 'lowContrast':
      return 'qr.warning.lowContrast';
    case 'eccNearlyExhausted':
      return 'qr.warning.eccNearlyExhausted';
    case 'logoExceedsEccBudget':
      return 'qr.warning.logoExceedsEccBudget';
    case 'riskyFinderShape':
      return 'qr.warning.riskyFinderShape';
  }
}

/**
 * Render and encode the QR into the requested image format, returning the blob,
 * raw bytes, QR metadata, and the resolved format descriptor.
 */
export async function renderToBlob(
  input: RenderInput & { formatId: number }
): Promise<{
  blob: Blob;
  bytes: Uint8Array;
  qrInfo: QrCodeInfo;
  format: DownloadFormat;
}> {
  return withRenderer(input, async ({ qr, renderer }) => {
    const qrInfo: QrCodeInfo = {
      version: qr.version().value(),
      size: qr.size(),
      ecc: ECC_NAMES[qr.errorCorrectionLevel()] ?? 'Unknown',
      mask: qr.mask().value(),
      fileSize: 0,
    };

    const formatOption =
      DOWNLOAD_FORMATS.find((item) => item.id === input.formatId) ??
      DOWNLOAD_FORMATS[0];

    let blob: Blob;
    let bytes: Uint8Array;

    if (formatOption.isSvg) {
      const svgString = await new Promise<string>((resolve) => {
        requestAnimationFrame(() => {
          resolve(renderer.renderSvg());
        });
      });
      bytes = new TextEncoder().encode(svgString);
      blob = new Blob([svgString], { type: formatOption.mime });
    } else {
      bytes = await renderer.render(formatOption.id);
      blob = new Blob([new Uint8Array(bytes)], { type: formatOption.mime });
    }

    qrInfo.fileSize = bytes.length;
    return { blob, bytes, qrInfo, format: formatOption };
  });
}
