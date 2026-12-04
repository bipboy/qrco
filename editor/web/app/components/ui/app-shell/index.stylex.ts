import * as stylex from "@stylexjs/stylex";

/* StyleX styles for AppShell - a flex column layout host that replaces
 * HdsAppFrame. Header is sticky at top, main fills remaining space,
 * footer sits at the bottom in normal flow.
 */

export const styles = stylex.create({
	root: {
		display: "flex",
		flexDirection: "column",
		height: "100dvh",
		width: "100%",
		overflow: "hidden",
	},

	header: {
		flexShrink: 0,
		zIndex: 100,
	},

	main: {
		display: "flex",
		flexDirection: "column",
		flex: "1",
		minWidth: "0",
		minHeight: "0",
		overflow: "auto",
	},

	footer: {
		flexShrink: 0,
	},
});

export const cn = {
	root: stylex.props(styles.root).className,
	header: stylex.props(styles.header).className,
	main: stylex.props(styles.main).className,
	footer: stylex.props(styles.footer).className,
};
