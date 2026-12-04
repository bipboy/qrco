import { colors, radii, sizing } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

export const styles = stylex.create({
	root: {
		display: "flex",
		flexDirection: "column",
		gap: sizing.scale600,
	},

	row: {
		display: "flex",
		flexDirection: "row",
		width: "100%",
		gap: sizing.scale600,
		alignItems: "center",
	},

	actions: {
		display: "flex",
		flexDirection: "row",
		gap: sizing.scale600,
		width: "100%",
		alignItems: "center",
	},

	fileInfo: {
		display: "flex",
		flexDirection: "row",
		gap: sizing.scale400,
	},

	preview: {
		width: "2rem",
		height: "2rem",
		objectFit: "contain",
		borderRadius: radii.buttonBorderRadiusMini,
		borderWidth: "1px",
		borderStyle: "solid",
		borderColor: colors.backgroundSecondary,
	},

	fileMeta: {
		display: "flex",
		flexDirection: "column",
	},

	// We render meta + hint via basestrom typography (BstParagraphSmall);
	// extra styles below only zero out browser margin.
	paragraphReset: {
		margin: 0,
		lineHeight: "1.4",
	},

	sliderSection: {
		display: "flex",
		flexDirection: "column",
		width: "100%",
		marginTop: sizing.scale800,
	},

	sliderSectionTight: {
		marginTop: sizing.scale600,
	},

	sliderHeader: {
		display: "flex",
		alignItems: "center",
		flexDirection: "row",
		justifyContent: "space-between",
	},

	// Slider overrides to make it full-width inside the card, with a bit
	slider: {
		paddingLeft: 0,
		paddingRight: 0,
	},
});

export const cn = {
	root: stylex.props(styles.root).className,
	row: stylex.props(styles.row).className,
	actions: stylex.props(styles.actions).className,
	fileInfo: stylex.props(styles.fileInfo).className,
	preview: stylex.props(styles.preview).className,
	fileMeta: stylex.props(styles.fileMeta).className,
	sliderSection: stylex.props(styles.sliderSection).className,
	sliderSectionSize: stylex.props(
		styles.sliderSection,
		styles.sliderSectionTight,
	).className,
	sliderHeader: stylex.props(styles.sliderHeader).className,
};

export const o = {
	paragraphReset: { root: styles.paragraphReset },
	slider: { track: styles.slider, tickBar: styles.slider },
} as const;
