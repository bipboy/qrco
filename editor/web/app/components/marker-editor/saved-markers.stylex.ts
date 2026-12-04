import { colors, sizing } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

export const styles = stylex.create({
	root: {
		display: "flex",
		flexDirection: "column",
		gap: sizing.scale600,
	},

	header: {
		display: "flex",
		flexDirection: "row",
		alignItems: "center",
		justifyContent: "space-between",
		width: "100%",
	},

	headerActions: {
		display: "flex",
		flexDirection: "row",
		gap: sizing.scale400,
		alignItems: "center",
	},

	list: {
		display: "flex",
		flexWrap: "wrap",
		gap: sizing.scale400,
	},

	item: {
		display: "flex",
		alignItems: "center",
		gap: "0.25rem",
		padding: "0.25rem",
		borderWidth: "2px",
		borderStyle: "solid",
		borderColor: colors.borderStateDisabled,
		borderRadius: "8px",
		backgroundColor: colors.backgroundPrimary,
	},

	itemActive: {
		borderColor: colors.borderAccent,
		boxShadow: `0 0 0 1px ${colors.borderAccent}`,
	},

	selectButton: {
		display: "flex",
		alignItems: "center",
		justifyContent: "center",
		padding: 0,
		borderWidth: 0,
		borderStyle: "none",
		background: "transparent",
		cursor: "pointer",
	},

	preview: {
		display: "block",
		lineHeight: 0,
	},

	buttons: {
		display: "flex",
		flexDirection: "column",
		gap: "2px",
	},

	empty: {
		display: "flex",
		flexDirection: "column",
		alignItems: "center",
		gap: sizing.scale400,
		padding: sizing.scale600,
		borderWidth: "1px",
		borderStyle: "dashed",
		borderColor: colors.borderStateDisabled,
		borderRadius: "8px",
		textAlign: "center",
		opacity: 0.7,
	},
});

export function itemClass(active: boolean): string | undefined {
	const { className } = stylex.props(
		styles.item,
		active ? styles.itemActive : null,
	);
	return className || undefined;
}

export const cn = {
	root: stylex.props(styles.root).className,
	header: stylex.props(styles.header).className,
	headerActions: stylex.props(styles.headerActions).className,
	list: stylex.props(styles.list).className,
	selectButton: stylex.props(styles.selectButton).className,
	preview: stylex.props(styles.preview).className,
	buttons: stylex.props(styles.buttons).className,
	empty: stylex.props(styles.empty).className,
};
