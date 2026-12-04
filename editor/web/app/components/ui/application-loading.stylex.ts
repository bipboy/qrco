import * as stylex from "@stylexjs/stylex";

export const styles = stylex.create({
	root: {
		position: "fixed",
		inset: 0,
		display: "flex",
		alignItems: "center",
		justifyContent: "center",
	},

	rootBlack: {
		backgroundColor: "#000",
	},

	rootWhite: {
		backgroundColor: "#FFF",
	},
});

export const cn = {
	rootBlack: stylex.props(styles.root, styles.rootBlack).className,
	rootWhite: stylex.props(styles.root, styles.rootWhite).className,
};
