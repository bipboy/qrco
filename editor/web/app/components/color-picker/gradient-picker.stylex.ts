import { typography } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";
import { t } from "./tokens.stylex";

export const styles = stylex.create({
	anchor: {
		display: "flex",
		flexDirection: "column",
		alignItems: "flex-start",
		gap: "0.25rem",
	},

	anchorDisabled: {
		opacity: 0.5,
		pointerEvents: "none",
	},

	anchorButton: {
		display: "inline-block",
		verticalAlign: "middle",
		position: "relative",
	},

	swatchWrap: {
		position: "absolute",
		inset: 0,
		pointerEvents: "none",
		borderRadius: "inherit",
		overflow: "hidden",
	},

	swatchSurface: {
		width: "100%",
		height: "100%",
		borderRadius: "inherit",
	},

	label: {
		fontFamily: typography.primaryFontFamily,
		fontSize: "0.775rem",
		marginInlineStart: "0.25rem",
	},

	labelDisabled: {
		cursor: "not-allowed",
		opacity: 0.6,
	},

	// ── Trigger swatch button ──────────────────────────────────────────────

	triggerButton: {
		position: "relative",
		minWidth: "2.5rem",
		minHeight: "2.5rem",
		width: "2.5rem",
		height: "2.5rem",
		padding: 0,
		overflow: "hidden",
		borderRadius: "6px",
		borderColor: t.border,
		borderWidth: "2px",
		borderStyle: "solid",
		background: "transparent",
		cursor: "pointer",
		":disabled": { cursor: "not-allowed", opacity: 0.5 },
	},

	// ── Popover ────────────────────────────────────────────────────────────

	backdrop: {
		// position/z-index handled in popover.css.
	},

	popover: {
		fontFamily:
			'IBM Plex Sans, system-ui, "Helvetica Neue", Helvetica, Arial, sans-serif',
		display: "flex",
		flexDirection: "column",
		gap: 0,
		width: "20.5rem",
		maxWidth: "calc(100vw - 20px)",
		overflowX: "hidden",
		overflowY: "auto",
		overscrollBehavior: "contain",
		WebkitOverflowScrolling: "touch",
		borderRadius: "0.5rem",
		borderColor: t.border,
		borderWidth: "1px",
		borderStyle: "solid",
		backgroundColor: t.surface,
		padding: "1rem",
		boxShadow:
			"0 1px 2px rgba(0,0,0,0.04), 0 8px 32px rgba(0,0,0,0.16), 0 16px 64px rgba(0,0,0,0.08)",
	},

	popoverHeader: {
		display: "flex",
		flexDirection: "row",
		justifyContent: "space-between",
		alignItems: "center",
		marginBottom: "1rem",
	},

	modeButtons: {
		display: "flex",
		flexDirection: "row",
		gap: "0.375rem",
	},

	// ── Gradient tab ───────────────────────────────────────────────────────

	tabContent: {
		display: "flex",
		flexDirection: "column",
		gap: "1rem",
	},

	tabColors: {
		display: "flex",
		flexDirection: "row",
		alignItems: "flex-start",
		marginTop: "0.5rem",
		gap: "0.75rem",
	},

	tabSettings: {
		display: "flex",
		flexDirection: "column",
		gap: "0.75rem",
		paddingBottom: "1.75rem",
		borderBottomColor: t.border,
		borderBottomWidth: "1px",
		borderBottomStyle: "solid",
	},

	tabAngleRow: {
		display: "flex",
		flexDirection: "column",
		gap: "0.375rem",
	},

	tabRatioRow: {
		display: "flex",
		flexDirection: "column",
		gap: "0.375rem",
	},
});

export const cn = {
	anchor: stylex.props(styles.anchor).className,
	anchorDisabled: stylex.props(styles.anchor, styles.anchorDisabled).className,
	anchorButton: stylex.props(styles.anchorButton).className,
	swatchWrap: stylex.props(styles.swatchWrap).className,
	swatchSurface: stylex.props(styles.swatchSurface).className,
	label: stylex.props(styles.label).className,
	labelDisabled: stylex.props(styles.label, styles.labelDisabled).className,

	triggerButton: stylex.props(styles.triggerButton).className,

	backdrop: stylex.props(styles.backdrop).className,
	popover: stylex.props(styles.popover).className,
	popoverHeader: stylex.props(styles.popoverHeader).className,
	modeButtons: stylex.props(styles.modeButtons).className,

	tabContent: stylex.props(styles.tabContent).className,
	tabColors: stylex.props(styles.tabColors).className,
	tabSettings: stylex.props(styles.tabSettings).className,
	tabAngleRow: stylex.props(styles.tabAngleRow).className,
	tabRatioRow: stylex.props(styles.tabRatioRow).className,
};
