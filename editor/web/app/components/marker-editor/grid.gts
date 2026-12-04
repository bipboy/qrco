import { htmlSafe } from '@ember/template';
import Component from '@glimmer/component';
import type {
  CustomFinderPath,
  CustomFinderPattern,
} from 'showcase/types/marker-editor';
import './grid.css';

type SafeString = ReturnType<typeof htmlSafe>;

export interface MarkerGridSignature {
  Args: {
    /** Cleaned-geometry classification result (already in unit-box space). */
    pattern: CustomFinderPattern | null;
  };
  Element: HTMLDivElement;
}

/**
 * Visual mirror of `FinderLayout::standard()` (Rust): a 21×21 lattice with the
 * outer 5 rings as frame, a single neutral ring, and the center 9×9 as the eye.
 * Keep these in sync with `concentric(21, 5, 1)` in `custom_parse.rs`.
 */
const GRID = 21;
const FRAME_RINGS = 5;
const NEUTRAL_RINGS = 1;

const FRAME_FILL = '#1d4ed8';
const EYE_FILL = '#059669';

/** Zone fill colours (with alpha for the background overlay). */
const FRAME_ZONE_FILL = 'rgba(29, 78, 216, 0.1)';
const EYE_ZONE_FILL = 'rgba(5, 150, 105, 0.12)';

/** Cell size in unit-box coordinates (0–1). */
const CELL = (1 / GRID).toFixed(6);

/** Inset of the neutral ring (in unit-box 0–1 coords). */
const NEUTRAL_INSET = (FRAME_RINGS / GRID).toFixed(6);
const NEUTRAL_SIZE = (1 - (FRAME_RINGS / GRID) * 2).toFixed(6);

/** Inset of the eye zone. */
const EYE_INSET = ((FRAME_RINGS + NEUTRAL_RINGS) / GRID).toFixed(6);
const EYE_SIZE = (1 - ((FRAME_RINGS + NEUTRAL_RINGS) / GRID) * 2).toFixed(6);

function svgFillRule(rule: CustomFinderPath['fillRule']): string {
  return rule === 'evenOdd' ? 'evenodd' : 'nonzero';
}

/**
 * Static zone + grid SVG (never changes). Built once at module level.
 * Consists of: frame zone rect, neutral clearout, eye zone rect, grid lines.
 */
const ZONE_SVG = [
  // Frame zone: the full square
  `<rect x="0" y="0" width="1" height="1" fill="${FRAME_ZONE_FILL}"/>`,
  // Neutral ring: clears the inner area (white)
  `<rect x="${NEUTRAL_INSET}" y="${NEUTRAL_INSET}" width="${NEUTRAL_SIZE}" height="${NEUTRAL_SIZE}" fill="white"/>`,
  // Eye zone
  `<rect x="${EYE_INSET}" y="${EYE_INSET}" width="${EYE_SIZE}" height="${EYE_SIZE}" fill="${EYE_ZONE_FILL}"/>`,
  // Grid lines via pattern
  `<defs><pattern id="mg-lines" width="${CELL}" height="${CELL}" patternUnits="userSpaceOnUse">`,
  `<rect width="${CELL}" height="${CELL}" fill="none" stroke="rgba(0,0,0,0.04)" stroke-width="0.001"/></pattern></defs>`,
  `<rect x="0" y="0" width="1" height="1" fill="url(#mg-lines)"/>`,
].join('');

/**
 * The finder placement canvas: a lightweight SVG with zone rects (frame /
 * neutral / eye), a grid-line pattern, and a live preview built from the
 * classifier's cleaned geometry. Replaces the old 441-div grid with a single
 * SVG element (~10 DOM nodes total).
 *
 * The SVG stretches to fill its container width and maintains 1:1 aspect ratio,
 * mirroring how the QR display canvas behaves in the main editor.
 */
export default class MarkerGrid extends Component<MarkerGridSignature> {
  /**
   * Full SVG content: static zones + dynamic classified paths.
   * The zones never change; only the path portion updates on reclassify.
   */
  get svgContent(): SafeString {
    const p = this.args.pattern;
    let paths = '';

    if (p) {
      const parts: string[] = [];
      for (const path of p.frame) {
        parts.push(
          `<path d="${path.d}" fill-rule="${svgFillRule(path.fillRule)}" fill="${FRAME_FILL}"/>`
        );
      }
      for (const path of p.eye) {
        parts.push(
          `<path d="${path.d}" fill-rule="${svgFillRule(path.fillRule)}" fill="${EYE_FILL}"/>`
        );
      }
      paths = parts.join('');
    }

    return htmlSafe(
      `<svg class="marker-grid__svg" viewBox="0 0 1 1" xmlns="http://www.w3.org/2000/svg" preserveAspectRatio="xMidYMid meet">${ZONE_SVG}${paths}</svg>`
    );
  }

  <template>
    <div class="marker-grid" ...attributes>
      {{this.svgContent}}
    </div>
  </template>
}
