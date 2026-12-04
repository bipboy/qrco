import * as stylex from "@stylexjs/stylex";

export const styles = stylex.create({
	// Banner flush inside the display panel - no side margins.
	bannerNoMargin: {
		marginTop: "8px",
		marginRight: "0px",
		marginBottom: "0px",
		marginLeft: "0px",
	},
});

export const o = {
	banner: { root: styles.bannerNoMargin },
} as const;
