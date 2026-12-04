import { sizing } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

export const styles = stylex.create({
	typeButtons: {
		display: "flex",
		flexDirection: "row",
		flexWrap: "wrap",
		alignItems: "stretch",
		gap: "0.5rem",
		width: "100%",
		minWidth: 0,
	},

	typeButtonRoot: {
		flexGrow: 1,
		flexBasis: "auto",
		minWidth: "100px",
		overflow: "hidden",
		textOverflow: "ellipsis",
		whiteSpace: "nowrap",
		maxWidth: "180px",
	},

	bannerNoMargin: {
		marginTop: "16px",
		marginRight: "0px",
		marginBottom: "16px",
		marginLeft: "0px",
	},

	groupsRoot: {
		display: "flex",
		flexDirection: "column",
		gap: sizing.scale900,
		width: "100%",
	},

	group: {
		display: "flex",
		flexDirection: "column",
		gap: sizing.scale600,
	},
});

export const cn = {
	typeButtons: stylex.props(styles.typeButtons).className,
	groupsRoot: stylex.props(styles.groupsRoot).className,
	group: stylex.props(styles.group).className,
};

export const o = {
	typeButton: { root: styles.typeButtonRoot },
	banner: { root: styles.bannerNoMargin },
} as const;
