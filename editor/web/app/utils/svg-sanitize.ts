/**
 * SVG sanitizer for uploaded finder markers, backed by DOMPurify (SVG profile).
 *
 * Runs once on upload; only the sanitized string is ever stored or re-parsed.
 * DOMPurify strips active content (scripts, event handlers, `javascript:` and
 * external references, foreign objects) while keeping presentational geometry.
 *
 * Defense-in-depth note: the marker pipeline never injects raw uploaded SVG
 * into the live DOM - geometry is read by Rust (`usvg`) and the preview is
 * rebuilt from cleaned path data. This sanitizer hardens the *stored* artifact.
 */

import DOMPurify from 'dompurify';

export interface SanitizeResult {
  ok: boolean;
  svg?: string;
  error?: string;
}

/**
 * Sanitize an uploaded SVG string. Returns the cleaned serialization, or an
 * error when the input is not usable SVG. Browser-only (DOMPurify needs a DOM).
 */
export function sanitizeSvg(input: string): SanitizeResult {
  if (typeof window === 'undefined') {
    return { ok: false, error: 'SVG sanitizer requires a browser environment' };
  }

  const clean = DOMPurify.sanitize(input, {
    USE_PROFILES: { svg: true, svgFilters: true },
    // Markers never need links, scripts, or foreign/external content.
    FORBID_TAGS: ['script', 'foreignObject', 'a', 'use', 'image'],
    FORBID_ATTR: ['href', 'xlink:href'],
  });

  const trimmed = clean.trim();
  if (!trimmed) {
    return { ok: false, error: 'validation.svg.invalid' };
  }
  if (!/^<svg[\s>]/i.test(trimmed)) {
    return { ok: false, error: 'validation.svg.root' };
  }

  return { ok: true, svg: trimmed };
}
