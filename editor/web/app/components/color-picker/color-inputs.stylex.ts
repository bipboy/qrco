import * as stylex from "@stylexjs/stylex";
import { t } from "./tokens.stylex.ts";

/* StyleX for the numeric/text color inputs row (HEX / RGB / HSL / HSB / OKLCH
 * + alpha + copy). References only `--cp-*` tokens. */

export const styles = stylex.create({
	root: {
		display: "flex",
		flexDirection: "column",
		gap: "0.5rem",
		marginBottom: "1rem",
	},

	row: {
		display: "flex",
		flexDirection: "row",
		alignItems: "stretch",
		gap: "0.375rem",
	},

	// Format chooser (native select for built-in a11y / keyboard).
	formatSelect: {
		appearance: "auto",
		flexShrink: 0,
		minWidth: "5rem",
		height: "2rem",
		padding: "0 0.375rem",
		fontSize: "0.75rem",
		fontWeight: 600,
		color: t.fg,
		backgroundColor: t.surfaceRaised,
		borderColor: t.border,
		borderWidth: "1px",
		borderStyle: "solid",
		borderRadius: "6px",
		cursor: "pointer",
		outline: {
			default: "none",
			":focus-visible": "none",
		},
		boxShadow: {
			default: "none",
			":focus-visible": `0 0 0 2px ${t.accent}`,
		},
	},

	// Group of channel fields; grows to fill the row.
	fields: {
		display: "flex",
		flex: 1,
		flexDirection: "row",
		gap: "0.25rem",
		minWidth: 0,
	},

	field: {
		display: "flex",
		flex: 1,
		flexDirection: "column",
		alignItems: "center",
		minWidth: 0,
		gap: "2px",
	},

	// HEX field grows more than numeric channels.
	fieldWide: {
		flex: 3,
	},

	input: {
		width: "100%",
		minWidth: 0,
		height: "2rem",
		padding: "0 0.375rem",
		fontSize: "0.75rem",
		fontVariantNumeric: "tabular-nums",
		textAlign: "center",
		color: t.fg,
		backgroundColor: t.surface,
		borderColor: {
			default: t.border,
			":focus-visible": t.accent,
		},
		borderWidth: "1px",
		borderStyle: "solid",
		borderRadius: "6px",
		outline: {
			default: "none",
			":focus-visible": "none",
		},
		boxShadow: {
			default: "none",
			":focus-visible": `0 0 0 1px ${t.accent}`,
		},
	},

	inputInvalid: {
		borderColor: "#ef4444",
		boxShadow: "0 0 0 1px #ef4444",
	},

	fieldLabel: {
		fontSize: "0.625rem",
		lineHeight: 1,
		color: t.fgMuted,
		textTransform: "uppercase",
		letterSpacing: "0.04em",
	},

	copyButton: {
		display: "inline-flex",
		alignItems: "center",
		justifyContent: "center",
		flexShrink: 0,
		width: "2rem",
		height: "2rem",
		padding: 0,
		color: t.fgMuted,
		backgroundColor: {
			default: t.surfaceRaised,
			":hover": t.surfaceSunken,
		},
		borderColor: t.border,
		borderWidth: "1px",
		borderStyle: "solid",
		borderRadius: "6px",
		cursor: "pointer",
		outline: {
			default: "none",
			":focus-visible": "none",
		},
		boxShadow: {
			default: "none",
			":focus-visible": `0 0 0 2px ${t.accent}`,
		},
	},

	copyButtonDone: {
		color: "#16a34a",
	},
});

export const cn = {
	root: stylex.props(styles.root).className,
	row: stylex.props(styles.row).className,
	formatSelect: stylex.props(styles.formatSelect).className,
	fields: stylex.props(styles.fields).className,
	field: stylex.props(styles.field).className,
	fieldWide: stylex.props(styles.field, styles.fieldWide).className,
	input: stylex.props(styles.input).className,
	inputInvalid: stylex.props(styles.input, styles.inputInvalid).className,
	fieldLabel: stylex.props(styles.fieldLabel).className,
	copyButton: stylex.props(styles.copyButton).className,
	copyButtonDone: stylex.props(styles.copyButton, styles.copyButtonDone)
		.className,
};
