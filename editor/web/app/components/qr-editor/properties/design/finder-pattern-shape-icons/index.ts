import CircleIcon from "./circle";
import CornerBLIcon from "./corner-bl";
import CornerBRIcon from "./corner-br";
import CornerTLIcon from "./corner-tl";
import CornerTRIcon from "./corner-tr";
import DropBLIcon from "./drop-bl";
import DropBRIcon from "./drop-br";
import DropTLIcon from "./drop-tl";
import DropTRIcon from "./drop-tr";
import HeptagonIcon from "./heptagon";
import HexagonIcon from "./hexagon";
import LeafDiagonalTLBRIcon from "./leaf-diagonal-tlbr";
import LeafDiagonalTRBLIcon from "./leaf-diagonal-trbl";
import OctagonIcon from "./octagon";
import PentagonIcon from "./pentagon";
import RhombusIcon from "./rhombus";
import RoundedSquareIcon from "./rounded-square";
import SquareIcon from "./square";
import SquircleIcon from "./squircle";
import TicketBottomIcon from "./ticket-bottom";
import TicketLeftIcon from "./ticket-left";
import TicketRightIcon from "./ticket-right";
import TicketTopIcon from "./ticket-top";

// Ordered: basic geometries (0-7), then RoundedSquare corner-radii presets
// (8-21). All radii are defined in the Rust core - the front end only selects
// a shape by value (no corner-radii map here).
export const FINDER_SHAPE_ICON_COMPONENTS = [
	SquareIcon, // 0
	CircleIcon, // 1
	RoundedSquareIcon, // 2
	OctagonIcon, // 3 - 8 sides
	HeptagonIcon, // 4 - 7 sides
	HexagonIcon, // 5 - 6 sides
	PentagonIcon, // 6 - 5 sides
	RhombusIcon, // 7 - 4 sides (diamond)
	// RoundedSquare variants (8-17)
	LeafDiagonalTRBLIcon, // 8 - diagonal TR+BL
	LeafDiagonalTLBRIcon, // 9 - diagonal TL+BR
	TicketTopIcon, // 10 - top rounded
	TicketBottomIcon, // 11 - bottom rounded
	TicketLeftIcon, // 12 - left rounded
	TicketRightIcon, // 13 - right rounded
	DropTLIcon, // 14 - sharp TL
	DropTRIcon, // 15 - sharp TR
	DropBRIcon, // 16 - sharp BR
	DropBLIcon, // 17 - sharp BL
	// Single rounded corner (rest sharp) - core presets (18-21)
	CornerTLIcon, // 18 - only TL rounded
	CornerTRIcon, // 19 - only TR rounded
	CornerBRIcon, // 20 - only BR rounded
	CornerBLIcon, // 21 - only BL rounded
	SquircleIcon, // 22 - superellipse
];
