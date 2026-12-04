import { sizing } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

/**
 * The QR editor's grid layout lives in `index.css` (plain CSS) - StyleX's
 * `grid-template` shorthand mishandles responsive specificity in dev. This file
 * only holds component overrides that genuinely need theme tokens.
 */

const qrOverrides = stylex.create({
	drawerBody: {
		marginTop: sizing.scale750,
		marginBottom: sizing.scale750,
		marginLeft: sizing.scale750,
		marginRight: sizing.scale750,
	},
});

export const o = {
	drawer: { body: qrOverrides.drawerBody },
} as const;
