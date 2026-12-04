import * as stylex from "@stylexjs/stylex";

/* StyleX styles for the export panel.
 * Replaces export/index.css. The panel is a vertical stack with a
 * single section that holds a wrap-flex grid of format buttons.
 */

export const styles = stylex.create({
	root: {
		display: "flex",
		flexDirection: "column",
		gap: "1rem",
	},

	section: {
		display: "flex",
		flexDirection: "column",
		gap: "0.5rem",
	},

	formats: {
		flexGrow: 1,
		display: "flex",
		flexWrap: "wrap",
		gap: "0.25rem",
	},
});

export const cn = {
	root: stylex.props(styles.root).className,
	section: stylex.props(styles.section).className,
	formats: stylex.props(styles.formats).className,
};
