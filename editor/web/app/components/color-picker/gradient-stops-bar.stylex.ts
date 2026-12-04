import * as stylex from "@stylexjs/stylex";
import { t } from "./tokens.stylex.ts";

/* StyleX for the editable gradient stops bar (Figma-style track + draggable
 * stop handles). References only `--cp-*` tokens. */

const CHECKERED = `linear-gradient(45deg, #e5e5e5 25%, transparent 25%),
                   linear-gradient(45deg, transparent 75%, #e5e5e5 75%),
                   linear-gradient(45deg, transparent 75%, #e5e5e5 75%),
                   linear-gradient(45deg, #e5e5e5 25%, transparent 25%)`;

export const styles = stylex.create({
	root: {
		display: "flex",
		flexDirection: "column",
		gap: "0.5rem",
	},

	// Wrapper provides the checkerboard behind translucent stops.
	trackWrap: {
		position: "relative",
		height: "1.5rem",
		borderRadius: "50px",
		borderColor: t.border,
		borderWidth: "1px",
		borderStyle: "solid",
		backgroundImage: CHECKERED,
		backgroundPosition: "0 0, 0 0, -4px -4px, 4px 4px",
		backgroundSize: "8px 8px",
		cursor: "copy",
	},

	track: {
		position: "absolute",
		inset: 0,
		borderRadius: "50px",
	},

	// Row holding the stop handles; sits over the track.
	handles: {
		position: "absolute",
		insetBlock: 0,
		insetInline: "0.5rem", // inset so edge stops aren't clipped
		pointerEvents: "none",
	},

	handle: {
		position: "absolute",
		top: "50%",
		width: "18px",
		height: "18px",
		marginLeft: "-7px",
		borderRadius: "50%",
		backgroundColor: "#fff",
		borderColor: "#fff",
		borderWidth: "2px",
		borderStyle: "solid",
		boxShadow: "0 0 0 1px rgba(0,0,0,0.4), 0 1px 3px rgba(0,0,0,0.4)",
		cursor: "grab",
		pointerEvents: "auto",
		transform: "translateY(-50%)",
		transitionProperty: "box-shadow, transform",
		transitionDuration: "0.1s",
		transitionTimingFunction: "ease",
		outline: {
			default: "none",
			":focus-visible": "none",
		},
	},

	handleSelected: {
		boxShadow: `0 0 0 2px ${t.accent}, 0 1px 3px rgba(0,0,0,0.4)`,
		transform: "translateY(-50%) scale(1.15)",
		zIndex: 2,
	},

	handleInner: {
		position: "absolute",
		inset: "0px",
		borderRadius: "50%",
	},
});

export const cn = {
	root: stylex.props(styles.root).className,
	trackWrap: stylex.props(styles.trackWrap).className,
	track: stylex.props(styles.track).className,
	handles: stylex.props(styles.handles).className,
	handle: stylex.props(styles.handle).className,
	handleSelected: stylex.props(styles.handle, styles.handleSelected).className,
	handleInner: stylex.props(styles.handleInner).className,
};
