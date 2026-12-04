import { typography } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";
import { t } from "./tokens.stylex.ts";

const CHECKERED = `linear-gradient(45deg, #e5e5e5 25%, transparent 25%),
                   linear-gradient(45deg, transparent 75%, #e5e5e5 75%),
                   linear-gradient(45deg, transparent 75%, #e5e5e5 75%),
                   linear-gradient(45deg, #e5e5e5 25%, transparent 25%)`;
const CHECKERED_POS = "0 0, 0 0, -4px -4px, 4px 4px";
const CHECKERED_SIZE = "8px 8px";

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
		border: "none",
	},

	label: {
		fontFamily: typography.primaryFontFamily,
		fontSize: "0.775rem",
		marginInlineStart: "0.25rem",
		maxWidth: "32px",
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
		// position/z-index handled in popover.css to win against any
		// runtime stacking-context surprises.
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

	headerTitle: {
		margin: 0,
		fontSize: "0.875rem",
		fontWeight: 600,
		lineHeight: 1.2,
		color: t.fg,
	},

	// ── Saturation × Value grid ────────────────────────────────────────────

	grid: {
		position: "relative",
		width: "100%",
		height: "192px",
		marginBottom: "2rem",
		backgroundImage: `linear-gradient(to bottom, transparent 0%, #000 100%),
                          linear-gradient(to right, #fff 0%, transparent 100%)`,
		borderRadius: "8px",
		cursor: "crosshair",
	},

	gridHandle: {
		position: "absolute",
		zIndex: 10,
		width: "16px",
		height: "16px",
		marginTop: "-8px",
		marginLeft: "-8px",
		backgroundColor: "#fff",
		borderRadius: "50%",
		boxShadow: "0 0 0 2px #fff, 0 2px 4px rgba(0, 0, 0, 0.35)",
		pointerEvents: "none",
		transitionProperty: "transform",
		transitionDuration: "0.1s",
		transitionTimingFunction: "ease",
	},

	gridHandleActive: {
		transform: "scale(1.3)",
	},

	// ── Hue / alpha sliders ────────────────────────────────────────────────

	controls: {
		display: "flex",
		alignItems: "center",
		gap: "16px",
		marginBottom: "2rem",
	},

	sliders: {
		display: "flex",
		flex: 1,
		flexDirection: "column",
		gap: "16px",
	},

	sliderContainer: {
		position: "relative",
		height: "16px",
		borderRadius: "10px",
	},

	// Native <input type="range"> with a custom thumb that follows the
	// current color. The gradient track is set inline via `style=`.
	sliderInput: {
		display: "block",
		appearance: "none",
		WebkitAppearance: "none",
		width: "100%",
		height: "16px",
		borderColor: t.border,
		borderWidth: "1px",
		borderStyle: "solid",
		background: "transparent",
		borderRadius: "10px",
		cursor: "pointer",
	},

	preview: {
		position: "relative",
		flexShrink: 0,
		width: "48px",
		height: "48px",
		overflow: "hidden",
		borderRadius: "50%",
		borderColor: t.border,
		borderWidth: "1px",
		borderStyle: "solid",
	},

	previewColor: {
		position: "absolute",
		inset: 0,
	},

	checkered: {
		backgroundImage: CHECKERED,
		backgroundPosition: CHECKERED_POS,
		backgroundSize: CHECKERED_SIZE,
	},

	// ── Presets / recent ───────────────────────────────────────────────────

	presets: {
		paddingTop: "16px",
		paddingBottom: "16px",
		borderStyle: "solid",
		borderWidth: "1px",
		borderColor: t.border,
	},

	presetsGrid: {
		display: "grid",
		gridTemplateColumns: "repeat(auto-fill, 24px)",
		gap: "8px",
		justifyContent: "start",
	},

	swatch: {
		width: "24px",
		height: "24px",
		borderRadius: "8px",
		borderColor: t.border,
		borderWidth: "1px",
		borderStyle: "solid",
		padding: 0,
		cursor: "pointer",
		backgroundClip: "padding-box",
		transitionProperty: "transform, box-shadow",
		transitionDuration: "0.08s",
		transitionTimingFunction: "ease",

		":hover": {
			transform: "translateY(-1px)",
		},

		":focus-visible": {
			outline: "none",
			boxShadow: `0 0 0 2px ${t.accent}`,
		},
	},

	swatchSelected: {
		boxShadow: `0 0 0 2px ${t.borderStrong}`,
	},

	swatchNone: {
		backgroundImage: `${CHECKERED},
            linear-gradient(135deg, transparent 46%, #ef4444 47%, #ef4444 53%, transparent 54%)`,
		backgroundPosition: `${CHECKERED_POS}, 0 0`,
		backgroundSize: `${CHECKERED_SIZE}, ${CHECKERED_SIZE}, ${CHECKERED_SIZE}, ${CHECKERED_SIZE}, 100% 100%`,
	},

	recent: {
		paddingTop: "12px",
		borderTopColor: t.border,
		borderTopWidth: "1px",
		borderTopStyle: "solid",
	},

	recentLabel: {
		display: "block",
		fontSize: "0.6875rem",
		color: t.fgMuted,
		marginBottom: "8px",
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
	headerTitle: stylex.props(styles.headerTitle).className,

	grid: stylex.props(styles.grid).className,
	gridHandle: stylex.props(styles.gridHandle).className,
	gridHandleActive: stylex.props(styles.gridHandle, styles.gridHandleActive)
		.className,

	controls: stylex.props(styles.controls).className,
	sliders: stylex.props(styles.sliders).className,
	sliderContainer: stylex.props(styles.sliderContainer).className,
	sliderContainerCheckered: stylex.props(
		styles.sliderContainer,
		styles.checkered,
	).className,
	sliderInput: stylex.props(styles.sliderInput).className,
	preview: stylex.props(styles.preview).className,
	previewCheckered: stylex.props(styles.preview, styles.checkered).className,
	previewColor: stylex.props(styles.previewColor).className,

	presets: stylex.props(styles.presets).className,
	presetsGrid: stylex.props(styles.presetsGrid).className,
	swatch: stylex.props(styles.swatch).className,
	swatchSelected: stylex.props(styles.swatch, styles.swatchSelected).className,
	swatchNone: stylex.props(styles.swatch, styles.swatchNone).className,
	swatchNoneSelected: stylex.props(
		styles.swatch,
		styles.swatchNone,
		styles.swatchSelected,
	).className,

	recent: stylex.props(styles.recent).className,
	recentLabel: stylex.props(styles.recentLabel).className,
};
