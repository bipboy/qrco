import * as stylex from "@stylexjs/stylex";

/* StyleX styles for the local EmptyState component.
 * Mirrors baseweb's "All caught up" sample: centered column flex,
 * spacing driven by basestrom sizing tokens (scale500/650/1600).
 */

export const styles = stylex.create({
	root: {
		display: "flex",
		flexDirection: "column",
		alignItems: "center",
		textAlign: "center",
		paddingTop: "32px",
		paddingBottom: "32px",
		paddingLeft: "16px",
		paddingRight: "16px",
	},

	iconSlot: {
		display: "inline-flex",
		alignItems: "center",
		justifyContent: "center",
		color: "var(--token-color-foreground-faint, #4B4B4B)",
	},

	title: {
		paddingTop: "14px", // scale550-ish - between 14 and 16
		paddingBottom: "12px", // scale500
		margin: 0,
		color: "var(--token-color-foreground-primary, #000000)",
	},

	message: {
		paddingBottom: "14px", // scale550
		margin: 0,
		maxWidth: "420px",
		color: "var(--token-color-foreground-faint, #4B4B4B)",
	},

	actionSlot: {
		display: "flex",
		alignItems: "center",
		justifyContent: "center",
		gap: "8px",
		flexWrap: "wrap",
	},
});

export const cn = {
	root: stylex.props(styles.root).className,
	iconSlot: stylex.props(styles.iconSlot).className,
	actionSlot: stylex.props(styles.actionSlot).className,
};

export const o = {
	title: { root: styles.title },
	message: { root: styles.message },
} as const;
