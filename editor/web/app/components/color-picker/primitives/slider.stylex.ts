import * as stylex from "@stylexjs/stylex";
import { t } from "../tokens.stylex.ts";

/* StyleX for the plain range slider primitive (gradient angle / radial ratio).
 * The track is a filled progress bar; the thumb itself is painted in
 * `./slider.css` because StyleX cannot emit vendor pseudo-elements. */

export const styles = stylex.create({
	root: {
		display: "flex",
		flexDirection: "column",
		gap: "0.375rem",
	},

	header: {
		display: "flex",
		flexDirection: "row",
		justifyContent: "space-between",
		alignItems: "baseline",
	},

	label: {
		fontSize: "0.75rem",
		color: t.fgMuted,
	},

	value: {
		fontSize: "0.75rem",
		fontVariantNumeric: "tabular-nums",
		color: t.fg,
	},

	input: {
		appearance: "none",
		WebkitAppearance: "none",
		display: "block",
		width: "100%",
		height: "6px",
		margin: 0,
		borderRadius: "999px",
		background: "transparent",
		cursor: "pointer",
		outline: {
			default: "none",
			":focus-visible": "none",
		},
	},
});

export const cn = {
	root: stylex.props(styles.root).className,
	header: stylex.props(styles.header).className,
	label: stylex.props(styles.label).className,
	value: stylex.props(styles.value).className,
	input: stylex.props(styles.input).className,
};
