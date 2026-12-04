import { module, test } from "qunit";

import {
	applyToPoint,
	IDENTITY_TRANSFORM,
	type MarkerTransform,
	toAffineCoeffs,
	toCssMatrix,
} from "showcase/utils/marker-transform";

const EPS = 1e-9;

module("Unit: marker-transform (grid ↔ affine contract)", () => {
	test("identity transform yields kurbo identity coefficients", (assert) => {
		assert.deepEqual(
			toAffineCoeffs(IDENTITY_TRANSFORM),
			[1, 0, 0, 1, 0, 0],
			"identity = [1,0,0,1,0,0] = artwork fills the grid",
		);
	});

	test("rotation pivots on the grid center", (assert) => {
		const t: MarkerTransform = {
			...IDENTITY_TRANSFORM,
			rotation: Math.PI / 2,
		};
		// Center is fixed under a pivot rotation.
		const [cx, cy] = applyToPoint(t, 0.5, 0.5);
		assert.ok(
			Math.abs(cx - 0.5) < EPS && Math.abs(cy - 0.5) < EPS,
			"center fixed",
		);
		// Right-middle (1, 0.5) rotates 90° CCW about center → bottom-middle (0.5, 1).
		const [x, y] = applyToPoint(t, 1, 0.5);
		assert.ok(
			Math.abs(x - 0.5) < EPS && Math.abs(y - 1) < EPS,
			`(1,0.5)→(${x},${y})`,
		);
	});

	test("independent axis scale (stretch) pivots on center", (assert) => {
		const t: MarkerTransform = { ...IDENTITY_TRANSFORM, scaleX: 2 };
		// x stretches about 0.5: 0.5 + (1 - 0.5) * 2 = 1.5; y untouched.
		const [x, y] = applyToPoint(t, 1, 0.5);
		assert.ok(
			Math.abs(x - 1.5) < EPS && Math.abs(y - 0.5) < EPS,
			`(1,0.5)→(${x},${y})`,
		);
	});

	test("translation is expressed in unit-box units", (assert) => {
		const t: MarkerTransform = { ...IDENTITY_TRANSFORM, tx: 0.1, ty: -0.2 };
		const [x, y] = applyToPoint(t, 0, 0);
		assert.ok(
			Math.abs(x - 0.1) < EPS && Math.abs(y + 0.2) < EPS,
			`(0,0)→(${x},${y})`,
		);
	});

	test("flipX mirrors across the vertical center axis", (assert) => {
		const t: MarkerTransform = { ...IDENTITY_TRANSFORM, flipX: true };
		// Center stays put; left edge (0, 0.5) maps to the right edge (1, 0.5).
		const [cx, cy] = applyToPoint(t, 0.5, 0.5);
		assert.ok(
			Math.abs(cx - 0.5) < EPS && Math.abs(cy - 0.5) < EPS,
			"center fixed under flip",
		);
		const [x, y] = applyToPoint(t, 0, 0.5);
		assert.ok(
			Math.abs(x - 1) < EPS && Math.abs(y - 0.5) < EPS,
			`(0,0.5)→(${x},${y})`,
		);
	});

	test("CSS matrix mirrors the affine with translation scaled to pixels", (assert) => {
		const gridPx = 350;
		const t: MarkerTransform = { ...IDENTITY_TRANSFORM, tx: 0.1, ty: -0.2 };
		const [a, b, c, d, e, f] = toAffineCoeffs(t);
		assert.strictEqual(
			toCssMatrix(t, gridPx),
			`matrix(${a}, ${b}, ${c}, ${d}, ${e * gridPx}, ${f * gridPx})`,
			"DOM preview reuses the same affine, only translation is px-scaled",
		);
	});
});
