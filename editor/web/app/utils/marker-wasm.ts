/**
 * Marker-specific WASM glue, isolated from the typed render engine.
 *
 * `classifyFinderSvg` is a fresh export of `qrco_render`; it only appears in the
 * generated `qrcode-pkg` typings after `npm run build:wasm`. Until then (and to
 * keep the untyped boundary in one place) we declare its signature here and
 * cast the shared module.
 */

import type { CustomFinderPattern } from 'showcase/types/marker-editor';
import { DEFAULT_QR_SETTINGS } from 'showcase/types/qr-editor';
import type { AffineCoeffs } from 'showcase/utils/marker-transform';
import {
  type QrValidationReport,
  validateRender,
} from 'showcase/utils/qr-render-engine';
import { loadQrWasm } from 'showcase/utils/qr-wasm';

/** The marker creator surface added to `qrco_render`'s WASM module. */
interface MarkerWasmSurface {
  classifyFinderSvg(
    svg: string,
    transform?: number[],
    layout?: unknown
  ): CustomFinderPattern;
}

/** Fixed payload for the background scannability harness. */
const VALIDATION_PAYLOAD = 'https://bipboys.com';

/**
 * Classify a sanitized SVG into a `CustomFinderPattern` for the given
 * placement. An empty pattern (`frame`/`eye` both empty) means the artwork is
 * not positioned on the grid yet - surface that as "not in place", not an
 * error. `layout` defaults to the standard 21×21 finder on the Rust side.
 */
export async function classifyMarker(
  svg: string,
  transform: AffineCoeffs
): Promise<CustomFinderPattern> {
  const wasm = await loadQrWasm();
  const surface = wasm as unknown as MarkerWasmSurface;
  return surface.classifyFinderSvg(svg, transform);
}

/**
 * Background scannability check: render a base QR template with the marker
 * applied to all three corners and validate the result.
 *
 * Applying to all three is the **conservative test harness**, not a corner
 * decision - if a code still decodes with every finder replaced, it decodes for
 * any subset the main editor might later choose.
 */
export async function validateMarker(
  pattern: CustomFinderPattern
): Promise<QrValidationReport> {
  const wasm = await loadQrWasm();

  // A plain black-on-white base template; the marker overrides all finders.
  const settings = structuredClone(DEFAULT_QR_SETTINGS);
  settings.render.size = 512;

  // `validateRender` owns encode → configure → validate → cleanup. We tunnel
  // the custom pattern in through a per-call hook so the shared render engine
  // stays unaware of marker assets (main-editor integration is separate).
  return validateRender({
    wasm,
    settings,
    text: VALIDATION_PAYLOAD,
    finderCustom: pattern,
  });
}
