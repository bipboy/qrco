/**
 * The transform contract between the marker editor's 7×7 grid and the Rust
 * `classifyFinderSvg` creator.
 *
 * Both sides speak **unit-box coordinates** `[0,1]²` (the finder canvas). The
 * editor stores a *decomposed* transform (position / scale / rotation) which is
 * friendly to sliders, and composes it into a single affine on demand:
 *
 *   point_final = affine * point_unit
 *
 * - The affine is emitted as the 6 kurbo coefficients `[a, b, c, d, e, f]`
 *   (matrix `|a c e; b d f|`, i.e. `x' = a·x + c·y + e`, `y' = b·x + d·y + f`)
 *   and passed straight to `classifyFinderSvg`. Identity = "the artwork fills
 *   the grid".
 * - For the DOM preview the very same affine is reused, with the translation
 *   scaled to pixels via {@link toCssMatrix}, so what the user drags is exactly
 *   what Rust classifies - no drift.
 *
 * Rotation and scale pivot on the grid center `(0.5, 0.5)`, matching the mental
 * model of nudging artwork that starts centered in the grid.
 */

/** Decomposed, slider-friendly placement in unit-box space. */
export interface MarkerTransform {
	/** Horizontal offset, in unit-box units (1 = full grid side). */
	tx: number;
	/** Vertical offset, in unit-box units. */
	ty: number;
	/** Horizontal scale factor (independent axis = "stretch"). */
	scaleX: number;
	/** Vertical scale factor. */
	scaleY: number;
	/** Rotation in radians (counter-clockwise). */
	rotation: number;
	/** Mirror across the vertical axis (flip left↔right). */
	flipX: boolean;
	/** Mirror across the horizontal axis (flip top↔bottom). */
	flipY: boolean;
}

/** A 2×3 affine in kurbo's `[a, b, c, d, e, f]` coefficient order. */
export type AffineCoeffs = [number, number, number, number, number, number];

/** A 2×3 affine as a struct (internal compose form). */
interface Affine {
	a: number;
	b: number;
	c: number;
	d: number;
	e: number;
	f: number;
}

/** Pivot for rotation/scale: the center of the unit box. */
const PIVOT = 0.5;

/** The neutral transform: artwork fills the grid, centered, unrotated. */
export const IDENTITY_TRANSFORM: MarkerTransform = {
	tx: 0,
	ty: 0,
	scaleX: 1,
	scaleY: 1,
	rotation: 0,
	flipX: false,
	flipY: false,
};

const IDENTITY: Affine = { a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 };

/** Compose two affines: the result applies `n` first, then `m` (`m · n`). */
function mul(m: Affine, n: Affine): Affine {
	return {
		a: m.a * n.a + m.c * n.b,
		b: m.b * n.a + m.d * n.b,
		c: m.a * n.c + m.c * n.d,
		d: m.b * n.c + m.d * n.d,
		e: m.a * n.e + m.c * n.f + m.e,
		f: m.b * n.e + m.d * n.f + m.f,
	};
}

function translate(tx: number, ty: number): Affine {
	return { a: 1, b: 0, c: 0, d: 1, e: tx, f: ty };
}

function scale(sx: number, sy: number): Affine {
	return { a: sx, b: 0, c: 0, d: sy, e: 0, f: 0 };
}

function rotate(theta: number): Affine {
	const cos = Math.cos(theta);
	const sin = Math.sin(theta);
	return { a: cos, b: sin, c: -sin, d: cos, e: 0, f: 0 };
}

/**
 * Compose a decomposed {@link MarkerTransform} into a single affine:
 * `T(tx,ty) · T(pivot) · R(rotation) · S(±scaleX,±scaleY) · T(-pivot)`.
 *
 * A flip is a negative scale on that axis; pivoting on the center means the
 * mirror happens in place rather than translating the artwork off the grid.
 */
function compose(t: MarkerTransform): Affine {
	const toPivot = translate(PIVOT, PIVOT);
	const fromPivot = translate(-PIVOT, -PIVOT);
	const sx = t.scaleX * (t.flipX ? -1 : 1);
	const sy = t.scaleY * (t.flipY ? -1 : 1);
	const rs = mul(rotate(t.rotation), scale(sx, sy));
	const aboutPivot = mul(toPivot, mul(rs, fromPivot));
	return mul(translate(t.tx, t.ty), aboutPivot);
}

/**
 * The 6 affine coefficients for `classifyFinderSvg` (unit-box space).
 * Passing the result of {@link IDENTITY_TRANSFORM} yields kurbo's identity.
 */
export function toAffineCoeffs(t: MarkerTransform): AffineCoeffs {
	const m = compose(t);
	return [m.a, m.b, m.c, m.d, m.e, m.f];
}

/**
 * The same affine as a CSS `matrix(...)` for the DOM preview, with the
 * translation scaled from unit-box units to `gridPx` pixels. Apply this to the
 * artwork layer that is itself letterboxed to fill the `gridPx × gridPx` grid,
 * so the preview matches Rust classification exactly.
 */
export function toCssMatrix(t: MarkerTransform, gridPx: number): string {
	const m = compose(t);
	return `matrix(${m.a}, ${m.b}, ${m.c}, ${m.d}, ${m.e * gridPx}, ${m.f * gridPx})`;
}

/** Map a unit-box point through a transform (used by tests and hit-testing). */
export function applyToPoint(
	t: MarkerTransform,
	x: number,
	y: number,
): [number, number] {
	const m = compose(t);
	return [m.a * x + m.c * y + m.e, m.b * x + m.d * y + m.f];
}

// ── User-facing units ──────────────────────────────────────────────
//
// The stored transform is in unit-box / radians (good for math), but those are
// meaningless to a user nudging artwork. The controls speak whole percent and
// whole degrees, with firm steps, and snap on every change so a stored value is
// always a clean multiple - never a 6-decimal float drifting under the slider.

/** Offset slider bounds, in percent of the finder side. */
export const OFFSET_PERCENT = { min: -50, max: 50, step: 1 } as const;
/** Scale slider bounds, in percent (100 = original size). */
export const SCALE_PERCENT = { min: 20, max: 300, step: 5 } as const;
/** Rotation slider bounds, in degrees. */
export const ROTATION_DEGREES = { min: -180, max: 180, step: 5 } as const;

const DEG = Math.PI / 180;

/** Round `value` to the nearest multiple of `step`. */
function snap(value: number, step: number): number {
	return Math.round(value / step) * step;
}

/** Unit-box offset (e.g. 0.12) → whole percent (12). */
export function offsetToPercent(units: number): number {
	return Math.round(units * 100);
}

/** Whole percent (12) → snapped unit-box offset (0.12). */
export function percentToOffset(percent: number): number {
	return snap(percent, OFFSET_PERCENT.step) / 100;
}

/** Scale factor (1.5) → whole percent (150). */
export function scaleToPercent(factor: number): number {
	return Math.round(factor * 100);
}

/** Whole percent (150) → snapped scale factor (1.5). */
export function percentToScale(percent: number): number {
	return snap(percent, SCALE_PERCENT.step) / 100;
}

/** Radians → whole degrees. */
export function rotationToDegrees(radians: number): number {
	return Math.round(radians / DEG);
}

/** Degrees → snapped radians. */
export function degreesToRotation(degrees: number): number {
	return snap(degrees, ROTATION_DEGREES.step) * DEG;
}
