/* ──────────────────────────────────────────────────────────────────────────
 * Generic gradient model for the picker.
 *
 * Deliberately domain-free: the picker knows nothing about QR settings. A host
 * adapts its own model to/from `GradientValue` (see the QR adapter in
 * properties/design/gradient-adapter.ts). This is what lets the gradient
 * picker support an arbitrary number of positioned stops even when a given
 * host (the QR renderer) only persists a subset.
 * ──────────────────────────────────────────────────────────────────────── */

export type GradientType = "linear" | "radial";

export interface GradientStop {
	/** Any CSS-parseable color string. */
	color: string;
	/** Position along the gradient, 0–100 (percent). */
	position: number;
}

export interface GradientValue {
	type: GradientType;
	/** Ordered by position ascending; at least two stops. */
	stops: GradientStop[];
	/** Angle in radians, renderer convention: 0 = →, π/2 = ↓ (matches QR). */
	angle: number;
	/** Radial gradient ratio in percent (10–800). */
	radialRatio: number;
}

/** Sorts stops by position and returns a new array (does not mutate). */
export function sortStops(stops: GradientStop[]): GradientStop[] {
	return [...stops].sort((a, b) => a.position - b.position);
}

/** Clamps a position into the 0–100 range. */
export function clampPosition(position: number): number {
	return Math.max(0, Math.min(100, position));
}
