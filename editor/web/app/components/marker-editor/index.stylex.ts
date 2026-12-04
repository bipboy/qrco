import { lighting, sizing } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

/**
 * The marker editor's grid layout lives in `index.css` (plain CSS) - StyleX's
 * `grid-template` shorthand mishandles responsive specificity in dev. This file
 * keeps only the right-hand card (which needs theme tokens) and the component
 * overrides.
 */

const markerCard = stylex.create({
	base: {
		display: "flex",
		flexDirection: "column",
		width: "100%",
		borderRadius: sizing.scale500,
		boxShadow: {
			default: lighting.shadow500,
			"@media (max-width: 890px)": "none",
		},
		padding: {
			default: sizing.scale600,
			"@media (max-width: 890px)": "1rem",
		},
	},
});

export const markerLayout = {
	card: stylex.props(markerCard.base).className ?? "",
};

// ─── Component overrides ──────────────────────────────────────────────────────

const markerOverrides = stylex.create({
	bannerNoMargin: {
		marginTop: "24px",
		marginRight: "0px",
		marginBottom: "16px",
		marginLeft: "0px",
	},
	drawerBody: {
		marginTop: sizing.scale750,
		marginBottom: sizing.scale750,
		marginLeft: sizing.scale750,
		marginRight: sizing.scale750,
	},
});

export const o = {
	banner: { root: markerOverrides.bannerNoMargin },
	drawer: { body: markerOverrides.drawerBody },
} as const;
