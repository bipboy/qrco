//! Harmony-based palette generation with candidate scoring.
//!
//! Instead of returning the first color that merely passes a contrast gate
//! (the old greedy TS approach), we synthesize many full candidate palettes and
//! keep the highest-scoring one. The scoring function encodes a *restrained,
//! premium* aesthetic: guaranteed legibility, vivid-but-clean colors (penalize
//! gamut clipping and neon over-saturation), tasteful finder depth and smooth
//! gradient steps.

use super::color::{Color, gamut_clamp, max_chroma, oklab_distance, wcag_contrast};
use super::rng::Rng;

/// Minimum WCAG contrast between the module color and the background.
const MIN_MODULE_CONTRAST: f32 = 4.5;
/// Minimum contrast for gradient stops (slightly relaxed - gradients blend).
const MIN_GRADIENT_CONTRAST: f32 = 3.2;
/// Number of candidate palettes evaluated per design.
const CANDIDATES: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Harmony {
    Analogous,
    Complementary,
    Triadic,
    SplitComplementary,
    Monochromatic,
}

impl Harmony {
    /// Hue offsets (degrees) relative to the base hue.
    fn offsets(self) -> [f32; 5] {
        match self {
            Harmony::Analogous => [0.0, 28.0, -28.0, 14.0, -14.0],
            Harmony::Complementary => [0.0, 180.0, 12.0, 168.0, 192.0],
            Harmony::Triadic => [0.0, 120.0, 240.0, 60.0, 300.0],
            Harmony::SplitComplementary => [0.0, 150.0, 210.0, 30.0, 330.0],
            Harmony::Monochromatic => [0.0, 0.0, 0.0, 0.0, 0.0],
        }
    }
}

/// Pick a harmony, weighted toward calmer schemes for a premium feel.
fn pick_harmony(rng: &mut Rng) -> Harmony {
    // analogous, monochromatic and complementary read as more refined than the
    // busier triadic / split-complementary schemes.
    const SCHEMES: [Harmony; 5] = [
        Harmony::Analogous,
        Harmony::Monochromatic,
        Harmony::Complementary,
        Harmony::SplitComplementary,
        Harmony::Triadic,
    ];
    const WEIGHTS: [f32; 5] = [0.34, 0.24, 0.24, 0.10, 0.08];
    SCHEMES[rng.weighted(&WEIGHTS)]
}

/// A fully realized palette plus the colors needed to assemble a design.
#[derive(Clone, Debug)]
pub(crate) struct Palette {
    pub(crate) background: Color,
    pub(crate) module: Color,
    pub(crate) finder_outer: Color,
    pub(crate) finder_inner: Color,
    pub(crate) gradient: [Color; 3],
}

/// Background zone, chosen once per design so the light/clean/dark mix is
/// controlled by explicit weights rather than emerging from the candidate
/// search (vivid dark palettes tend to out-score light ones, which previously
/// skewed almost every result dark).
#[derive(Clone, Copy, Debug, PartialEq)]
enum BgZone {
    /// Near-white, essentially neutral - the classic "no background" look.
    Clean,
    /// Light, softly tinted canvas.
    Light,
    /// Deep, low-chroma dark canvas.
    Dark,
}

impl BgZone {
    fn is_light(self) -> bool {
        !matches!(self, BgZone::Dark)
    }
}

/// Pick a background zone. Light and clean dominate; dark is a tasteful
/// minority so it no longer overwhelms the output.
fn pick_bg_zone(rng: &mut Rng) -> BgZone {
    const ZONES: [BgZone; 3] = [BgZone::Clean, BgZone::Light, BgZone::Dark];
    const WEIGHTS: [f32; 3] = [0.34, 0.40, 0.26];
    ZONES[rng.weighted(&WEIGHTS)]
}

/// Generate a refined background within the given zone.
fn gen_background(rng: &mut Rng, zone: BgZone) -> Color {
    let h = rng.range(0.0, 360.0);
    match zone {
        BgZone::Clean => {
            // Whisper-neutral near-white: reads as no background at all.
            let l = rng.range(0.975, 0.998);
            let c = rng.range(0.0, max_chroma(l, h) * 0.05);
            gamut_clamp(l, c, h)
        }
        BgZone::Light => {
            let l = rng.range(0.92, 0.97);
            // Subtle tint: 0–22% of max chroma.
            let c = rng.range(0.0, max_chroma(l, h) * 0.22);
            gamut_clamp(l, c, h)
        }
        BgZone::Dark => {
            let l = rng.range(0.13, 0.22);
            let max_c = max_chroma(l, h);
            let c = rng.range(max_c * 0.08, max_c * 0.45);
            gamut_clamp(l, c, h)
        }
    }
}

/// Generate a foreground color on a target hue that clears `min_contrast`
/// against the background, biased toward rich, vivid color.
fn gen_foreground(
    rng: &mut Rng,
    bg: &Color,
    bg_is_light: bool,
    hue: f32,
    min_contrast: f32,
) -> Color {
    let mut best: Option<Color> = None;
    let mut best_contrast = 0.0;
    for _ in 0..24 {
        // Lightness + chroma window per background zone. On *dark* canvases the
        // foreground must stay in the mid lightness band (≈0.58–0.76): that is
        // where the sRGB gamut allows high chroma. Pushing it toward white (the
        // old 0.62–0.92 range) collapsed chroma and produced washed-out colors.
        let (l, c_lo, c_hi) = if bg_is_light {
            (rng.range(0.30, 0.55), 0.55, 0.88)
        } else {
            (rng.range(0.58, 0.76), 0.66, 0.96)
        };
        let max_c = max_chroma(l, hue);
        let c = rng.range(max_c * c_lo, max_c * c_hi);
        let color = Color::new(l, c, hue);
        let contrast = wcag_contrast(&color, bg);
        if contrast >= min_contrast {
            return color;
        }
        if contrast > best_contrast {
            best_contrast = contrast;
            best = Some(color);
        }
    }
    // Fallback: drive lightness to the opposite extreme for guaranteed contrast.
    best.unwrap_or_else(|| {
        let l = if bg_is_light { 0.2 } else { 0.72 };
        gamut_clamp(l, max_chroma(l, hue) * 0.85, hue)
    })
}

/// Build one candidate palette (within a fixed background zone) from the RNG.
fn gen_candidate(rng: &mut Rng, zone: BgZone) -> Palette {
    let harmony = pick_harmony(rng);
    let offsets = harmony.offsets();
    let bg_is_light = zone.is_light();
    let background = gen_background(rng, zone);
    let base_hue = rng.range(0.0, 360.0);

    let module = gen_foreground(
        rng,
        &background,
        bg_is_light,
        base_hue + offsets[0],
        MIN_MODULE_CONTRAST,
    );

    let finder_outer = gen_foreground(
        rng,
        &background,
        bg_is_light,
        base_hue + offsets[1],
        MIN_MODULE_CONTRAST,
    );

    // Inner finder: same hue family as the outer, lightness shifted for depth.
    let inner_l = if bg_is_light {
        (finder_outer.l - rng.range(0.08, 0.18)).max(0.08)
    } else {
        // Cap below the wash-out zone so the inner stays vivid on dark canvases.
        (finder_outer.l + rng.range(0.06, 0.14)).min(0.84)
    };
    let inner_h = finder_outer.h + rng.range(-7.0, 7.0);
    let inner_c = max_chroma(inner_l, inner_h) * rng.range(0.55, 0.85);
    let mut finder_inner = gamut_clamp(inner_l, inner_c, inner_h);
    if wcag_contrast(&finder_inner, &background) < MIN_MODULE_CONTRAST {
        finder_inner = gen_foreground(rng, &background, bg_is_light, inner_h, MIN_MODULE_CONTRAST);
    }

    // Gradient stops walk the harmony for a smooth multi-stop sweep.
    let gradient = [
        gen_foreground(
            rng,
            &background,
            bg_is_light,
            base_hue + offsets[0],
            MIN_GRADIENT_CONTRAST,
        ),
        gen_foreground(
            rng,
            &background,
            bg_is_light,
            base_hue + offsets[1],
            MIN_GRADIENT_CONTRAST,
        ),
        gen_foreground(
            rng,
            &background,
            bg_is_light,
            base_hue + offsets[2],
            MIN_GRADIENT_CONTRAST,
        ),
    ];

    Palette {
        background,
        module,
        finder_outer,
        finder_inner,
        gradient,
    }
}

/// Smooth bump centered on `[lo, hi]`: 1.0 inside the band, decaying outside.
fn band_score(value: f32, lo: f32, hi: f32, falloff: f32) -> f32 {
    if value < lo {
        (1.0 - (lo - value) / falloff).max(0.0)
    } else if value > hi {
        (1.0 - (value - hi) / falloff).max(0.0)
    } else {
        1.0
    }
}

/// Score a palette for the premium aesthetic. Higher is better; a hard
/// legibility failure returns a large negative value so it is never chosen.
fn score(p: &Palette) -> f32 {
    let module_contrast = wcag_contrast(&p.module, &p.background);
    if module_contrast < MIN_MODULE_CONTRAST {
        return -1000.0;
    }

    // 1. Contrast sweet spot: legible but not a harsh black-on-white slam.
    let contrast_score = band_score(module_contrast, 5.0, 11.0, 6.0);

    // 2. Module/background perceptual separation (clear figure-ground).
    let separation = oklab_distance(&p.module, &p.background);
    let separation_score = band_score(separation, 0.32, 0.75, 0.3);

    // 3. Saturation purity: reward chroma near (but not pinned at) the gamut
    //    edge. Permissive upper band so genuinely vivid colors aren't punished.
    let edge = max_chroma(p.module.l, p.module.h).max(1e-4);
    let purity = (p.module.c / edge).clamp(0.0, 1.0);
    let purity_score = band_score(purity, 0.55, 0.92, 0.35);

    // 4. Finder depth: pleasing inner/outer layering, not a flat blob.
    let finder_depth = oklab_distance(&p.finder_inner, &p.finder_outer);
    let depth_score = band_score(finder_depth, 0.04, 0.16, 0.12);

    // 5. Gradient smoothness: even, non-jarring steps between stops.
    let d1 = oklab_distance(&p.gradient[0], &p.gradient[1]);
    let d2 = oklab_distance(&p.gradient[1], &p.gradient[2]);
    let step_even = 1.0 - (d1 - d2).abs().min(0.4) / 0.4;
    let step_size = band_score((d1 + d2) * 0.5, 0.08, 0.35, 0.25);
    let gradient_score = 0.5 * step_even + 0.5 * step_size;

    // 6. Restraint: discourage piling several maxed-out colors together, but
    //    leave room for rich jewel tones (especially on dark canvases).
    let avg_c = (p.module.c + p.finder_outer.c + p.finder_inner.c) / 3.0;
    let restraint_score = band_score(avg_c, 0.06, 0.24, 0.16);

    2.0 * contrast_score
        + 2.0 * separation_score
        + 1.6 * purity_score
        + 1.2 * depth_score
        + 1.0 * gradient_score
        + 1.0 * restraint_score
}

/// Generate `CANDIDATES` palettes and return the best-scoring one. The
/// background zone is fixed up front so the candidate search optimizes colors
/// *within* that zone instead of biasing the light/dark mix.
pub(crate) fn best_palette(rng: &mut Rng) -> Palette {
    let zone = pick_bg_zone(rng);
    let mut best = gen_candidate(rng, zone);
    let mut best_score = score(&best);
    for _ in 1..CANDIDATES {
        let candidate = gen_candidate(rng, zone);
        let s = score(&candidate);
        if s > best_score {
            best_score = s;
            best = candidate;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn best_palette_is_legible() {
        for seed in 0..200u64 {
            let mut rng = Rng::seed(seed);
            let p = best_palette(&mut rng);
            let contrast = wcag_contrast(&p.module, &p.background);
            assert!(
                contrast >= MIN_MODULE_CONTRAST,
                "seed {seed}: module contrast {contrast} below {MIN_MODULE_CONTRAST}"
            );
        }
    }

    #[test]
    fn best_palette_colors_in_gamut() {
        for seed in 0..200u64 {
            let mut rng = Rng::seed(seed);
            let p = best_palette(&mut rng);
            assert!(p.background.in_gamut(), "seed {seed}: bg out of gamut");
            assert!(p.module.in_gamut(), "seed {seed}: module out of gamut");
            assert!(
                p.finder_outer.in_gamut(),
                "seed {seed}: finder outer out of gamut"
            );
            assert!(
                p.finder_inner.in_gamut(),
                "seed {seed}: finder inner out of gamut"
            );
            for (i, g) in p.gradient.iter().enumerate() {
                assert!(g.in_gamut(), "seed {seed}: gradient stop {i} out of gamut");
            }
        }
    }

    #[test]
    fn deterministic_for_same_seed() {
        let mut a = Rng::seed(123);
        let mut b = Rng::seed(123);
        let pa = best_palette(&mut a);
        let pb = best_palette(&mut b);
        assert_eq!(pa.module.to_css(), pb.module.to_css());
        assert_eq!(pa.background.to_css(), pb.background.to_css());
    }
}
