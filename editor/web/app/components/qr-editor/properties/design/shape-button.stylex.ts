import { colors } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

/* StyleX styles for the shared ShapeButton.
 * Replaces the legacy shape-design-button.css. The button renders
 * a single icon inside a square hit-area; selected state shows a
 * blue ring, hover/active surfaces follow the basestrom secondary
 * button language.
 */

export const styles = stylex.create({
	root: {
		display: "inline-flex",
		alignItems: "center",
		justifyContent: "center",
		boxSizing: "border-box",
		padding: "0.25rem",
		borderColor: "transparent",
		borderWidth: "2px",
		borderStyle: "solid",
		borderRadius: "6px",
		background: "transparent",
		color: colors.backgroundInverseSecondary,
		cursor: "pointer",
		transitionProperty: "background-color, color, border-color",
		transitionDuration: "120ms",
		backgroundColor: colors.backgroundSecondary,

		":hover": {
			backgroundColor: colors.backgroundAccentLight,
			color: colors.contentAccent,
			borderColor: colors.borderAccent,
		},

		":active": {
			color: colors.contentOnColor,
			borderColor: colors.borderAccentLight,
			backgroundColor: colors.backgroundAccent,
		},

		":focus-visible": {
			outlineWidth: "2px",
			outlineStyle: "solid",
			outlineColor: colors.borderSelected,
			outlineOffset: "2px",
		},
	},

	rootSelected: {
		color: colors.contentAccent,
		borderColor: colors.borderAccent,
	},

	// Size variants - hit areas mirror the legacy 24/28/32/48 sizes.
	size24: { minWidth: "1.5rem", minHeight: "1.5rem" },
	size28: { minWidth: "2rem", minHeight: "2rem" },
	size32: { minWidth: "2.5rem", minHeight: "2.5rem" },
	size48: { minWidth: "3rem", minHeight: "3rem" },
});

/** Public size tokens. */
export type ShapeButtonSize = 24 | 28 | 32 | 48;

const SIZE_STYLES: Record<ShapeButtonSize, stylex.StyleXStyles> = {
	24: styles.size24,
	28: styles.size28,
	32: styles.size32,
	48: styles.size48,
};

export function classFor(
	size: ShapeButtonSize,
	selected: boolean,
): string | undefined {
	const { className } = stylex.props(
		styles.root,
		SIZE_STYLES[size],
		selected ? styles.rootSelected : null,
	);
	return className || undefined;
}
