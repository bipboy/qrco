import { sizing } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

/* StyleX styles for the QR design panel.
 * Replaces design/index.css. Keeps the same row/column rhythm
 * for color rows, finder color cluster, and shape grids.
 */

export const styles = stylex.create({
	root: {
		width: "100%",
		flexShrink: 0,
		display: "flex",
		flexDirection: "column",
		gap: sizing.scale900,
	},

	section: {
		display: "flex",
		flexDirection: "column",
		gap: sizing.scale600,
	},

	sectionHeader: {
		display: "flex",
		flexDirection: "row",
		alignItems: "center",
		justifyContent: "space-between",
		width: "100%",
	},

	sectionHeaderGroup: {
		display: "flex",
		flexDirection: "row",
		gap: sizing.scale400,
		alignItems: "center",
	},

	colors: {
		display: "flex",
		flexDirection: "column",
		alignItems: "flex-start",
		gap: sizing.scale600,
		width: "100%",
	},

	colorRow: {
		display: "flex",
		flexDirection: "row",
		alignItems: "flex-start",
		gap: sizing.scale400,
		width: "100%",
	},

	finderColors: {
		display: "flex",
		flexDirection: "row",
		alignItems: "flex-start",
		gap: sizing.scale400,
		marginLeft: "auto",
		marginRight: sizing.scale800,
	},

	shapes: {
		display: "flex",
		flexDirection: "row",
		gap: sizing.scale400,
		flexWrap: "wrap",
	},
});

export const cn = {
	root: stylex.props(styles.root).className,
	section: stylex.props(styles.section).className,
	sectionHeader: stylex.props(styles.sectionHeader).className,
	sectionHeaderGroup: stylex.props(styles.sectionHeaderGroup).className,
	colors: stylex.props(styles.colors).className,
	colorRow: stylex.props(styles.colorRow).className,
	finderColors: stylex.props(styles.finderColors).className,
	shapes: stylex.props(styles.shapes).className,
};
