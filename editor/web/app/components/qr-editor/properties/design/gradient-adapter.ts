/* ──────────────────────────────────────────────────────────────────────────
 * QR ↔ generic gradient adapter.
 *
 * This is the execution-site contract that bridges the domain model
 * (`QrGradientSettings`, persisted to the WASM renderer) and the picker's
 * domain-free `GradientValue`. The color-picker package stays decoupled from
 * QR types; all knowledge of how QR stores gradients lives here.
 *
 * Important asymmetry: the picker supports an arbitrary number of positioned
 * stops, but the QR renderer currently persists only up to three colors at
 * implicit positions (0 / 50 / 100). On the way OUT we therefore down-project
 * the picker's stops onto the QR model:
 *   - 1st stop  → color1 (position ignored by renderer)
 *   - last stop → color2
 *   - a middle stop, if any → color3 (useColor3 = true)
 * Positions beyond this are not persisted (renderer limitation, not a picker
 * one). When the renderer gains real multi-stop support, only this file and
 * the QrGradientSettings type need to change.
 * ──────────────────────────────────────────────────────────────────────── */
import {
	type GradientStop,
	type GradientValue,
	sortStops,
} from "showcase/components/color-picker/gradient-types";
import type { QrGradientSettings } from "showcase/types/qr-editor";

/** QR → picker. `type: "none"` is treated as "linear" for editing purposes;
 *  the caller decides whether the gradient mode is active. */
export function qrGradientToValue(g: QrGradientSettings): GradientValue {
	const type = g.type === "radial" ? "radial" : "linear";
	const stops: GradientStop[] = [{ color: g.color1, position: 0 }];
	if (g.useColor3) {
		stops.push({ color: g.color3, position: 50 });
	}
	stops.push({ color: g.color2, position: 100 });

	return {
		type,
		stops: sortStops(stops),
		angle: g.startAngle ?? 0,
		radialRatio: g.radialRatio ?? 100,
	};
}

/** Picker → QR (partial update). Down-projects positioned stops onto the
 *  QR model's color1 / color2 / color3 slots. */
export function valueToQrGradient(
	v: GradientValue,
): Partial<QrGradientSettings> {
	const sorted = sortStops(v.stops);
	const first = sorted[0];
	const last = sorted[sorted.length - 1];

	const updates: Partial<QrGradientSettings> = {
		type: v.type,
		startAngle: v.angle,
		radialRatio: v.radialRatio,
	};

	if (first) updates.color1 = first.color;
	if (last) updates.color2 = last.color;

	// A representative middle stop (closest to 50%) becomes color3.
	if (sorted.length >= 3) {
		const middle = sorted
			.slice(1, -1)
			.reduce((best, s) =>
				Math.abs(s.position - 50) < Math.abs(best.position - 50) ? s : best,
			);
		updates.color3 = middle.color;
		updates.useColor3 = true;
	} else {
		updates.useColor3 = false;
	}

	return updates;
}
