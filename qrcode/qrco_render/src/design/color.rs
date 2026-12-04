//! OKLCH color helpers backed by the `palette` crate.
//!
//! We keep our own lightweight [`Color`] (lightness, chroma, hue-in-degrees)
//! and lean on `palette` only for the parts that are error-prone to hand-roll:
//! OKLCH→sRGB conversion (gamut testing), OKLCH→linear-sRGB (WCAG luminance)
//! and OKLCH→OKLab (perceptual distance). Output is a culori-parseable
//! `oklch(L C H)` string, matching what the TS pipeline already feeds through
//! `converter("oklch")` before handing hex to the WASM renderer.

use palette::convert::FromColorUnclamped;
use palette::{LinSrgb, Oklab, Oklch};

/// An OKLCH color: `l` in `[0,1]`, `c` absolute chroma (~`0..0.4`), `h` degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Color {
    pub(crate) l: f32,
    pub(crate) c: f32,
    pub(crate) h: f32,
}

/// Normalize a hue angle into `[0, 360)`.
pub(crate) fn norm_hue(h: f32) -> f32 {
    ((h % 360.0) + 360.0) % 360.0
}

#[inline]
fn in_unit(v: f32) -> bool {
    (-0.0005..=1.0005).contains(&v)
}

impl Color {
    pub(crate) fn new(l: f32, c: f32, h: f32) -> Self {
        Color {
            l: l.clamp(0.0, 1.0),
            c: c.max(0.0),
            h: norm_hue(h),
        }
    }

    #[inline]
    fn oklch(&self) -> Oklch {
        Oklch::new(self.l, self.c, self.h)
    }

    /// True if the color falls inside the sRGB gamut (no channel clipping).
    ///
    /// Uses *unclamped* conversion to linear sRGB: `palette`'s `FromColor`
    /// clamps results into the destination range, which would hide clipping.
    /// `FromColorUnclamped` preserves the out-of-range channels we test for.
    pub(crate) fn in_gamut(&self) -> bool {
        let lin: LinSrgb = LinSrgb::from_color_unclamped(self.oklch());
        in_unit(lin.red) && in_unit(lin.green) && in_unit(lin.blue)
    }

    /// WCAG relative luminance (0 = black, 1 = white).
    pub(crate) fn luminance(&self) -> f32 {
        let lin: LinSrgb = LinSrgb::from_color_unclamped(self.oklch());
        let r = lin.red.clamp(0.0, 1.0);
        let g = lin.green.clamp(0.0, 1.0);
        let b = lin.blue.clamp(0.0, 1.0);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// OKLab coordinates `(l, a, b)` for perceptual distance.
    fn oklab(&self) -> (f32, f32, f32) {
        let lab: Oklab = Oklab::from_color_unclamped(self.oklch());
        (lab.l, lab.a, lab.b)
    }

    /// Format as a culori-parseable `oklch(L C H)` string (alpha implied 1).
    pub(crate) fn to_css(&self) -> String {
        format!("oklch({:.4} {:.4} {:.2})", self.l, self.c, self.h)
    }
}

/// WCAG 2.x contrast ratio between two colors (1.0 ..= 21.0).
pub(crate) fn wcag_contrast(a: &Color, b: &Color) -> f32 {
    let l1 = a.luminance();
    let l2 = b.luminance();
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Perceptual distance in OKLab (Euclidean ΔE).
pub(crate) fn oklab_distance(a: &Color, b: &Color) -> f32 {
    let (al, aa, ab) = a.oklab();
    let (bl, ba, bb) = b.oklab();
    ((al - bl).powi(2) + (aa - ba).powi(2) + (ab - bb).powi(2)).sqrt()
}

/// Maximum displayable chroma for a given lightness + hue, via binary search
/// on the sRGB gamut boundary. Mirrors the previous TS `maxDisplayableChroma`.
pub(crate) fn max_chroma(l: f32, h: f32) -> f32 {
    let mut lo = 0.0_f32;
    let mut hi = 0.4_f32;
    while hi - lo > 0.0025 {
        let mid = (lo + hi) * 0.5;
        if Color::new(l, mid, h).in_gamut() {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// Clamp a color into the sRGB gamut by reducing chroma while preserving
/// lightness and hue (unlike a naive per-channel clamp, which shifts hue).
pub(crate) fn gamut_clamp(l: f32, c: f32, h: f32) -> Color {
    let candidate = Color::new(l, c, h);
    if candidate.in_gamut() {
        return candidate;
    }
    Color::new(l, max_chroma(l, h), h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pure_white_and_black_contrast_is_max() {
        let white = Color::new(1.0, 0.0, 0.0);
        let black = Color::new(0.0, 0.0, 0.0);
        let ratio = wcag_contrast(&white, &black);
        assert!(
            ratio > 20.0,
            "white/black contrast should approach 21, got {ratio}"
        );
    }

    #[test]
    fn gamut_clamp_yields_in_gamut() {
        // Request an absurd chroma that cannot exist at this lightness.
        let clamped = gamut_clamp(0.5, 0.9, 150.0);
        assert!(clamped.in_gamut());
        assert!(clamped.c <= 0.4);
    }

    #[test]
    fn max_chroma_is_displayable() {
        for h in [0.0, 60.0, 120.0, 240.0, 300.0] {
            let c = max_chroma(0.6, h);
            assert!(Color::new(0.6, c, h).in_gamut());
            // Just above the boundary should clip.
            assert!(!Color::new(0.6, c + 0.05, h).in_gamut());
        }
    }

    #[test]
    fn distance_is_zero_for_identical() {
        let a = Color::new(0.5, 0.1, 200.0);
        assert!(oklab_distance(&a, &a) < 1e-5);
    }

    #[test]
    fn css_is_oklch_form() {
        let s = Color::new(0.6, 0.12, 250.0).to_css();
        assert!(s.starts_with("oklch("), "got {s}");
    }
}
