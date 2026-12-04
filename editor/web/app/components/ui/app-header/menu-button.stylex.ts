import { colors } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

export const styles = stylex.create({
	root: {
		display: {
			default: "inline-flex",
			"@media (min-width: 1024px)": "none",
		},
		alignItems: "center",
		justifyContent: "center",
		gap: "6px",
		minHeight: "36px",
		paddingTop: "9px",
		paddingBottom: "9px",
		paddingLeft: "12px",
		paddingRight: "12px",
		color: colors.contentInversePrimary,
		backgroundColor: "transparent",
		borderWidth: "1px",
		borderStyle: "solid",
		borderColor: colors.borderInverseOpaque,
		borderRadius: "5px",
		cursor: "pointer",
		fontWeight: "400",
		fontFamily: "inherit",
		fontSize: "14px",
		lineHeight: "1rem",
		textDecoration: "none",
		outline: "none",
		position: "relative",
		isolation: "isolate",
		transition: "background-color 0.15s ease, border-color 0.15s ease",
	},

	rootHover: {
		":hover": {
			backgroundColor: colors.backgroundInverseSecondary,
			borderColor: colors.borderInverseOpaque,
		},
	},

	rootActive: {
		":active": {
			backgroundColor: colors.backgroundInversePrimary,
			borderColor: colors.borderInverseTransparent,
		},
	},

	rootFocus: {
		":focus-visible": {
			borderColor: colors.borderAccent,
			boxShadow: `inset 0 0 0 1px ${colors.borderAccent}, 0 0 0 3px ${colors.borderAccent}`,
		},
	},

	label: {
		userSelect: "none",
	},

	icon: {
		width: "16px",
		height: "16px",
		flexShrink: 0,
	},
});

export const cn = {
	root: stylex.props(
		styles.root,
		styles.rootHover,
		styles.rootActive,
		styles.rootFocus,
	).className,
	label: stylex.props(styles.label).className,
	icon: stylex.props(styles.icon).className,
};
