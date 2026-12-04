import { defineConsts } from "@stylexjs/stylex";

export const t = defineConsts({
	// Surfaces
	surface: "var(--cp-surface, #ffffff)",
	surfaceRaised: "var(--cp-surface-raised, #f3f3f3)",
	surfaceSunken: "var(--cp-surface-sunken, #e8e8e8)",
	// Content / text
	fg: "var(--cp-fg, #000000)",
	fgMuted: "var(--cp-fg-muted, #4b4b4b)",
	fgOnAccent: "var(--cp-fg-on-accent, #ffffff)",
	// Borders
	border: "var(--cp-border, #e5e5e5)",
	borderStrong: "var(--cp-border-strong, #000000)",
	// Accent / focus
	accent: "var(--cp-accent, #276ef1)",
	// Overlays
	hover: "var(--cp-hover, rgba(0, 0, 0, 0.04))",
	pressed: "var(--cp-pressed, rgba(0, 0, 0, 0.08))",
});
