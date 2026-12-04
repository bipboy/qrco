import { colors } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

/* ──────────────────────────────────────────────────────────────────────────
 * Theme bridge - the ONLY file in the color-picker that depends on a host
 * design system (here: basestrom).
 *
 * The picker core never imports basestrom. Every core stylex file references
 * the picker's own `--cp-*` custom properties (with standalone fallbacks), so
 * the component renders correctly with zero host dependencies.
 *
 * To re-skin the picker for another design system (or to ship it standalone),
 * replace the right-hand side of these mappings - nothing else changes. To
 * drop the dependency entirely, delete this file and stop applying
 * `cn.themeBridge`; the `--cp-*` fallbacks take over.
 *
 * The bridge class must be applied to BOTH the anchor and the portaled
 * popover, because the popover is rendered into `document.body` and is not a
 * DOM descendant of the anchor - custom properties only cascade to children.
 * ──────────────────────────────────────────────────────────────────────── */

export const theme = stylex.create({
	bridge: {
		// Surfaces
		"--cp-surface": colors.backgroundPrimary,
		"--cp-surface-raised": colors.backgroundSecondary,
		"--cp-surface-sunken": colors.backgroundTertiary,
		// Content / text
		"--cp-fg": colors.contentPrimary,
		"--cp-fg-muted": colors.contentSecondary,
		"--cp-fg-on-accent": colors.contentOnColor,
		// Borders
		"--cp-border": colors.borderOpaque,
		"--cp-border-strong": colors.borderSelected,
		// Accent / focus
		"--cp-accent": colors.accent,
		// Overlays
		"--cp-hover": colors.hoverOverlayAlpha,
		"--cp-pressed": colors.pressedOverlayAlpha,
	},
});

export const cn = {
	themeBridge: stylex.props(theme.bridge).className,
};
