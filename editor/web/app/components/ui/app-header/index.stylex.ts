import { colors } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

export const styles = stylex.create({
	root: {
		display: "flex",
		alignItems: "center",
		justifyContent: "space-between",
		height: "48px",
		paddingTop: "0",
		paddingBottom: "0",
		paddingLeft: "1rem",
		paddingRight: "1rem",
		backgroundColor: colors.backgroundInversePrimary,
		position: "relative",
		zIndex: 100,
	},

	start: {
		display: "flex",
		alignItems: "center",
	},

	end: {
		display: "flex",
		alignItems: "center",
		gap: "10px",
	},

	logoLink: {
		display: "flex",
		alignItems: "center",
		gap: "0.5rem",
		textDecoration: "none",
		color: "inherit",
		cursor: "pointer",
		":hover": {
			textDecoration: "none",
		},
	},

	title: {
		color: "#FFF",
		textTransform: "uppercase",
		letterSpacing: "0.02em",
	},
});

export const cn = {
	root: stylex.props(styles.root).className,
	start: stylex.props(styles.start).className,
	end: stylex.props(styles.end).className,
};

export const o = {
	logoLink: { root: styles.logoLink },
	title: { root: styles.title },
} as const;
