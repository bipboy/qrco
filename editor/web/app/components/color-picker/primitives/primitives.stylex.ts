import * as stylex from "@stylexjs/stylex";
import { t } from "../tokens.stylex.ts";

/* StyleX for the picker's own UI primitives (icon button, segmented control).
 * These replace the basestrom components the picker previously depended on.
 * They reference only `--cp-*` tokens (see ../tokens.ts). */

export const styles = stylex.create({
	// ── Icon button ────────────────────────────────────────────────────────
	iconButton: {
		display: "inline-flex",
		alignItems: "center",
		justifyContent: "center",
		flexShrink: 0,
		boxSizing: "border-box",
		width: "1.75rem",
		height: "1.75rem",
		padding: 0,
		color: t.fg,
		backgroundColor: {
			default: t.surfaceRaised,
			":hover": t.surfaceSunken,
		},
		borderColor: t.border,
		borderWidth: "1px",
		borderStyle: "solid",
		borderRadius: "6px",
		cursor: "pointer",
		transitionProperty: "background-color, box-shadow",
		transitionDuration: "0.1s",
		transitionTimingFunction: "ease",
		outline: {
			default: "none",
			":focus-visible": "none",
		},
		boxShadow: {
			default: "none",
			":focus-visible": `0 0 0 2px ${t.accent}`,
		},
		":disabled": {
			cursor: "not-allowed",
			opacity: 0.5,
		},
	},

	// ── Segmented control ────────────────────────────────────────────────────
	segmented: {
		display: "inline-flex",
		flexDirection: "row",
		padding: "2px",
		gap: "2px",
		backgroundColor: t.surfaceRaised,
		borderColor: t.border,
		borderWidth: "1px",
		borderStyle: "solid",
		borderRadius: "8px",
	},

	segment: {
		appearance: "none",
		display: "inline-flex",
		alignItems: "center",
		justifyContent: "center",
		minWidth: "4rem",
		padding: "0.25rem 0.625rem",
		fontSize: "0.8125rem",
		fontWeight: 500,
		lineHeight: 1.2,
		color: t.fgMuted,
		backgroundColor: "transparent",
		border: "none",
		borderRadius: "6px",
		cursor: "pointer",
		transitionProperty: "background-color, color, box-shadow",
		transitionDuration: "0.1s",
		transitionTimingFunction: "ease",
		outline: {
			default: "none",
			":focus-visible": "none",
		},
		boxShadow: {
			default: "none",
			":focus-visible": `0 0 0 2px ${t.accent}`,
		},
	},

	segmentActive: {
		color: t.fg,
		backgroundColor: t.surface,
		boxShadow: "0 1px 2px rgba(0, 0, 0, 0.12)",
	},
});

export const cn = {
	iconButton: stylex.props(styles.iconButton).className,
	segmented: stylex.props(styles.segmented).className,
	segment: stylex.props(styles.segment).className,
	segmentActive: stylex.props(styles.segment, styles.segmentActive).className,
};
