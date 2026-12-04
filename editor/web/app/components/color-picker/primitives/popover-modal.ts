import { modifier } from "ember-modifier";

/* ──────────────────────────────────────────────────────────────────────────
 * Popover modal behaviour: focus trap + Escape + focus return.
 *
 * Applied to the popover element. On insert it focuses the first focusable
 * element inside, traps Tab/Shift+Tab within the popover, closes on Escape,
 * and on teardown returns focus to whatever was focused before opening
 * (typically the trigger button).
 *
 * Reusable across both the solid and gradient pickers.
 * ──────────────────────────────────────────────────────────────────────── */

const FOCUSABLE =
	'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

function focusable(container: HTMLElement): HTMLElement[] {
	return Array.from(container.querySelectorAll<HTMLElement>(FOCUSABLE)).filter(
		(el) => el.offsetParent !== null || el === document.activeElement,
	);
}

interface PopoverModalArgs {
	onClose: () => void;
}

export const popoverModal = modifier(
	(element: HTMLElement, _pos: [], { onClose }: PopoverModalArgs) => {
		const previouslyFocused = document.activeElement as HTMLElement | null;

		const onKeydown = (e: KeyboardEvent): void => {
			if (e.key === "Escape") {
				e.stopPropagation();
				onClose();
				return;
			}
			if (e.key !== "Tab") return;

			const items = focusable(element);
			if (items.length === 0) {
				e.preventDefault();
				return;
			}
			const first = items[0] as HTMLElement;
			const last = items[items.length - 1] as HTMLElement;
			const active = document.activeElement as HTMLElement | null;

			if (e.shiftKey && active === first) {
				e.preventDefault();
				last.focus();
			} else if (!e.shiftKey && active === last) {
				e.preventDefault();
				first.focus();
			} else if (active && !element.contains(active)) {
				e.preventDefault();
				first.focus();
			}
		};

		element.addEventListener("keydown", onKeydown);

		// Focus the first focusable element once the popover is positioned.
		const raf = requestAnimationFrame(() => {
			const items = focusable(element);
			(items[0] ?? element).focus();
		});

		return () => {
			cancelAnimationFrame(raf);
			element.removeEventListener("keydown", onKeydown);
			// Return focus to the trigger if it's still in the document.
			if (previouslyFocused && document.contains(previouslyFocused)) {
				previouslyFocused.focus();
			}
		};
	},
);

export default popoverModal;
