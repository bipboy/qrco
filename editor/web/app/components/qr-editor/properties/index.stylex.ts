import { lighting, sizing } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

/* StyleX styles for the properties layout (right pane in the editor).
 * Replaces properties/index.css. The old "resolution" and "export" boxes
 * are now sections of a single BstCard, separated by a BstDivider.
 */

export const styles = stylex.create({
	root: {
		display: "flex",
		flexDirection: "column",
		width: "100%",
		boxSizing: "border-box",
	},

	tabs: {
		display: "flex",
		alignItems: "center",
		justifyContent: "space-between",
		gap: "1rem",
		padding: "1rem",
	},

	display: {
		width: "100%",
		display: "flex",
		flexDirection: "column",
		gap: "1rem",
		padding: "0px",
		boxSizing: "border-box",
	},

	cardReset: {
		display: "flex",
		flexDirection: "column",
		borderRadius: sizing.scale500,
		boxShadow: lighting.shadow500,
		marginBottom: "1rem",
		padding: sizing.scale600,
	},

	cardResetDrawer: {
		display: "flex",
		flexDirection: "column",
		paddingLeft: sizing.scale200,
		paddingRight: sizing.scale200,
		paddingTop: sizing.scale600,
	},

	// One section inside the unified card (resolution / design).
	cardSection: {
		display: "flex",
		flexDirection: "column",
		gap: sizing.scale700,
	},

	cardSectionHead: {
		display: "flex",
		flexDirection: "row",
		justifyContent: "space-between",
		width: "100%",
	},

	cardSectionLabelWrapper: {
		display: "flex",
		flexDirection: "column",
	},

	cardSectionLabel: {
		display: "flex",
		flexDirection: "row",
		width: "100%",
		alignItems: "center",
		justifyContent: "space-between",
	},

	resolutionFooter: {
		display: "flex",
		alignItems: "center",
		justifyContent: "space-between",
		gap: "0.25rem",
		marginTop: "0.25rem",
	},

	// Shared “muted” text rendered via BstParagraphSmall - zero margin.
	mutedReset: {
		margin: 0,
		opacity: 0.7,
	},

	// Heading rendered via BstLabelMedium - zero margin.
	headingReset: {
		margin: "0px",
	},

	subHeadingReset: {
		margin: "0px",
		fontWeight: "400 !important",
	},

	// Slider overrides to make it full-width inside the card, with a bit
	slider: {
		paddingLeft: 0,
		paddingRight: 0,
	},
});

export const cn = {
	root: stylex.props(styles.root).className,
	tabs: stylex.props(styles.tabs).className,
	display: stylex.props(styles.display).className,
	card: stylex.props(styles.cardReset).className,
	cardDrawer: stylex.props(styles.cardResetDrawer).className,
	cardSection: stylex.props(styles.cardSection).className,
	cardSectionHead: stylex.props(styles.cardSectionHead).className,
	cardSectionLabel: stylex.props(styles.cardSectionLabel).className,
	cardSectionLabelWrapper: stylex.props(styles.cardSectionLabelWrapper)
		.className,
	resolutionFooter: stylex.props(styles.resolutionFooter).className,
};

export const o = {
	muted: { root: styles.mutedReset },
	heading: { root: styles.headingReset },
	subHeading: { root: styles.subHeadingReset },
	slider: { track: styles.slider, tickBar: styles.slider },
} as const;
