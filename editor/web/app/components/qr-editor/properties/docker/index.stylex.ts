import { lighting, radii, sizing } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

const dockerAnimation = stylex.keyframes({
	from: {
		transform: "translateY(8px)",
		opacity: 0,
	},
	to: {
		transform: "translateY(0)",
		opacity: 1,
	},
});

export const styles = stylex.create({
	root: {
		display: "flex",
		flexDirection: "row",
		position: "relative",
		backgroundColor: "transparent",
		boxSizing: "border-box",
		padding: sizing.scale600,
	},

	bar: {
		display: "flex",
		flexDirection: "row",
		alignItems: "center",
		justifyContent: "space-between",
		boxSizing: "border-box",
		height: "64px",
		borderRadius: radii.buttonBorderRadius,
		width: "fit-content",
		pointerEvents: "auto",
		boxShadow: lighting.shallowBelow,
		zIndex: 1,
		animationName: dockerAnimation,
		animationDuration: "0.2s",
		animationTimingFunction: "ease-out",
		marginRight: "auto",
		marginLeft: "auto",
		maxWidth: "420px",
	},

	control: {
		display: "flex",
		justifyContent: "center",
		alignItems: "center",
		padding: sizing.scale400,
		gap: sizing.scale200,
	},

	button: {
		display: "inline-flex",
		position: "relative",
		padding: 0,
	},
});

export const cn = {
	root: stylex.props(styles.root).className,
	bar: stylex.props(styles.bar).className,
	control: stylex.props(styles.control).className,
	button: stylex.props(styles.button).className,
};
