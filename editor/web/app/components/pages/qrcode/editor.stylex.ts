import * as stylex from "@stylexjs/stylex";

/* StyleX styles for the QR editor page wrapper. */

export const styles = stylex.create({
	// Outer flex column - fills its parent (Frame.Main from AppShell).
	layout: {
		display: "flex",
		flexDirection: "column",
		flex: "1",
		width: "100%",
		height: "100%",
		minHeight: "0",
		alignItems: "center",
	},

	// Center the loading / error state inside the layout.
	centeredHost: {
		flex: "1",
		display: "flex",
		alignItems: "center",
		justifyContent: "center",
		padding: "32px",
	},

	// Stack for spinner + label during the loading state.
	loadingStack: {
		display: "flex",
		flexDirection: "column",
		alignItems: "center",
		gap: "16px",
		color: "var(--token-color-foreground-faint, #4B4B4B)",
	},

	// Card wrapper for non-recoverable states (no-webgpu / error).
	errorCard: {
		width: "100%",
		maxWidth: "560px",
	},

	loadingLabel: {
		color: "var(--token-color-foreground-faint, #4B4B4B)",
		margin: 0,
	},
});

export const cn = {
	layout: stylex.props(styles.layout).className,
	centeredHost: stylex.props(styles.centeredHost).className,
	loadingStack: stylex.props(styles.loadingStack).className,
	errorCard: stylex.props(styles.errorCard).className,
};

export const o = {
	loadingLabel: { root: styles.loadingLabel },
} as const;
