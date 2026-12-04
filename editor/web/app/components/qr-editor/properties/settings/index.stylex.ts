import { sizing } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

export const styles = stylex.create({
	root: {
		display: "flex",
		flexDirection: "column",
	},

	section: {
		display: "flex",
		flexDirection: "column",
		gap: sizing.scale600,
	},

	sectionHeader: {
		display: "flex",
		flexDirection: "column",
		gap: "0.25rem",
	},

	// Headings come from basestrom typography; we just zero out
	// any inherited browser margin and let the flex gap take over.
	heading: {
		margin: 0,
	},

	// Hint paragraphs sit below headings, slightly muted, no margin.
	hint: {
		margin: 0,
		opacity: 0.8,
	},

	spacer: {
		width: "100%",
		marginBottom: "16px",
		marginTop: "16px",
	},

	toggleSection: {
		display: "flex",
		flexDirection: "column",
		gap: sizing.scale600,
	},

	// Inline banner - keep it flush inside the panel, no outer margin.
	// Override all four margin sides because the basestrom Banner sets each
	// one as a separate atomic class (marginTop/Right/Bottom/Left).
	bannerNoMargin: {
		marginTop: "0px",
		marginRight: "0px",
		marginBottom: "16px",
		marginLeft: "0px",
	},

	bannerTitle: {
		fontSize: "13px",
		lineHeight: "20px",
	},
});

export const cn = {
	root: stylex.props(styles.root).className,
	section: stylex.props(styles.section).className,
	sectionHeader: stylex.props(styles.sectionHeader).className,
	spacer: stylex.props(styles.spacer).className,
	toggleSection: stylex.props(styles.toggleSection).className,
};

export const o = {
	heading: { root: styles.heading },
	hint: { root: styles.hint },
	banner: { root: styles.bannerNoMargin, message: styles.bannerTitle },
} as const;
