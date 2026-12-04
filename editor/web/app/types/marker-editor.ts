import type { MarkerTransform } from "showcase/utils/marker-transform";

/**
 * Types for the custom finder-marker editor - the editor's second mode.
 *
 * The mode produces a **marker asset**: a renderer-ready
 * `CustomFinderPattern` plus everything needed to re-open and tweak it later
 * (sanitized source SVG + placement transform). It does **not** decide which
 * corners use the marker - that stays in the main QR editor, which simply lists
 * saved markers as a finder option.
 *
 * The pattern shape mirrors the serde output of `qrco_render`'s
 * `CustomFinderPattern` (camelCase), so values round-trip through
 * `classifyFinderSvg` / `setFinderCustom*` without translation.
 */

/** Winding rule for a custom path (mirrors `qrco_render::FillRule`). */
export type FillRule = "nonZero" | "evenOdd";

/** A single fill path in normalized unit-box coordinates. */
export interface CustomFinderPath {
	/** SVG path data (`M`/`L`/`Q`/`C`/`Z` only), coordinates in `[0,1]`. */
	d: string;
	fillRule: FillRule;
}

/** A complete custom finder eye: outer frame + inner eye. */
export interface CustomFinderPattern {
	frame: CustomFinderPath[];
	eye: CustomFinderPath[];
	/**
	 * ID of the saved marker asset this pattern originated from. TS-only field
	 * used for highlight matching in the UI (not sent to WASM/Rust). Set by
	 * `selectFinderMarker` when assigning an asset; absent for transient or
	 * freshly-classified patterns that have not been persisted yet.
	 */
	sourceAssetId?: string;
}

/** `true` when the classifier produced no geometry → "not positioned". */
export function isPatternEmpty(p: CustomFinderPattern): boolean {
	return p.frame.length === 0 && p.eye.length === 0;
}

/** Structural equality for a list of fill paths (order-sensitive). */
function pathsEqual(a: CustomFinderPath[], b: CustomFinderPath[]): boolean {
	if (a.length !== b.length) return false;
	for (let i = 0; i < a.length; i++) {
		const pa = a[i];
		const pb = b[i];
		if (!pa || !pb) return false;
		if (pa.d !== pb.d || pa.fillRule !== pb.fillRule) return false;
	}
	return true;
}

/**
 * Whether two custom finder patterns are the same marker. Resilient by design,
 * because the same logical marker can exist as different object references
 * (library reload, asset overwrite) and may or may not carry a
 * `sourceAssetId` depending on when it was assigned:
 *
 *   1. reference identity - fast path within a single session;
 *   2. `sourceAssetId` - stable id when both sides carry it;
 *   3. structural geometry - the ultimate fallback, comparing the actual
 *      frame/eye path data so a marker assigned before ids existed still
 *      matches the library asset it was derived from.
 *
 * Marker counts are tiny (a handful), so the structural compare is cheap.
 */
export function customFinderPatternsEqual(
	a: CustomFinderPattern | null | undefined,
	b: CustomFinderPattern | null | undefined,
): boolean {
	if (!a || !b) return false;
	if (a === b) return true;
	if (a.sourceAssetId && b.sourceAssetId) {
		return a.sourceAssetId === b.sourceAssetId;
	}
	return pathsEqual(a.frame, b.frame) && pathsEqual(a.eye, b.eye);
}

/**
 * A saved marker asset persisted in IndexedDB. `svg` is always the sanitized
 * source (raw input is never stored), so re-opening for edits stays safe.
 */
export interface MarkerAsset {
	id: string;
	name: string;
	/** Sanitized source SVG (injections already stripped on upload). */
	svg: string;
	/** Placement over the finder grid, in unit-box space. */
	transform: MarkerTransform;
	/** Renderer-ready geometry from `classifyFinderSvg`. */
	pattern: CustomFinderPattern;
	createdAt: number;
}
