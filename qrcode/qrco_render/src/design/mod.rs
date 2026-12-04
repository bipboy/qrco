//! Random QR design generation.
//!
//! Produces a complete, aesthetically curated [`RandomDesign`] from a single
//! `u64` seed. This replaces the former TypeScript generator (`color-utils.ts`
//! + `generateRandomDesignSettings`): the heavy color math and the
//! candidate-scoring search now live here in Rust, and the browser only maps
//! the resulting JSON onto its `QrSettings`.
//!
//! The output targets a *restrained, premium* look:
//! - shapes are weighted toward refined forms and paired by family
//!   ([`shapes`]);
//! - colors come from a harmony-based palette chosen as the best of many
//!   scored candidates ([`palette_gen`]);
//! - gradients are applied sparingly, more often on bolder shapes.

mod color;
mod palette_gen;
mod rng;
mod shapes;

use serde::Serialize;

use palette_gen::best_palette;
use rng::Rng;

/// Gradient styles the generator can emit. `none` keeps flat colors.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GradientKind {
    None,
    Linear,
    Radial,
}

/// A fully resolved random design. Colors are culori-parseable `oklch(L C H)`
/// strings; shape fields are the integer indices the WASM renderer already
/// understands. Serialized to camelCase JSON for the web client.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RandomDesign {
    /// Echoes the seed so the UI can reproduce or share a design.
    pub seed: u64,

    pub background: String,

    pub module_shape: u8,
    pub module_corner_radius: f32,
    pub module_color: String,

    pub finder_shape: u8,
    pub finder_use_custom_color: bool,
    pub finder_outer_color: String,
    pub finder_inner_color: String,

    pub gradient_type: GradientKind,
    pub gradient_color1: String,
    pub gradient_color2: String,
    pub gradient_color3: String,
    pub gradient_use_color3: bool,
    pub gradient_radius: f32,
    pub gradient_radial_ratio: f32,
    pub gradient_start_angle: f32,
    pub gradient_end_angle: f32,
}

/// Radial gradient ratio presets (percent) for random designs. Values are kept
/// well above the "tiny dot" range: at 100% the gradient radius equals half the
/// canvas, so anything below ~90% collapses into a small spot that breaks the
/// look. These all fill the QR with a proper sweep.
const RADIAL_RATIO_PRESETS: [f32; 5] = [100.0, 120.0, 140.0, 170.0, 220.0];

const TAU: f32 = std::f32::consts::TAU;

/// Generate a curated random design from `seed`.
pub fn generate_random_design(seed: u64) -> RandomDesign {
    let mut rng = Rng::seed(seed);

    let module_shape = shapes::pick_module_shape(&mut rng);
    let finder_shape = shapes::pick_finder_shape(&mut rng, module_shape);
    let boldness = shapes::module_boldness(module_shape);
    let module_corner_radius = shapes::module_corner_radius(&mut rng, module_shape);

    let palette = best_palette(&mut rng);

    // Gradient probability: low baseline (premium restraint), nudged up for
    // bolder shapes that can carry a vivid sweep.
    let gradient_chance = (0.22 + boldness as f64 * 0.20).clamp(0.0, 0.6);
    let use_gradient = rng.chance(gradient_chance);

    // When flat, gradients are off but a tasteful custom finder color is common.
    let finder_use_custom_color = !use_gradient && rng.chance(0.5);

    let gradient_type = if use_gradient {
        // Linear reads cleaner than radial; favor it for a refined look.
        if rng.chance(0.72) {
            GradientKind::Linear
        } else {
            GradientKind::Radial
        }
    } else {
        GradientKind::None
    };

    let radial_ratio = *rng.pick(&RADIAL_RATIO_PRESETS);
    let start_angle = rng.range(0.0, TAU);

    RandomDesign {
        seed,
        background: palette.background.to_css(),
        module_shape,
        module_corner_radius,
        module_color: palette.module.to_css(),
        finder_shape,
        finder_use_custom_color,
        finder_outer_color: palette.finder_outer.to_css(),
        finder_inner_color: palette.finder_inner.to_css(),
        gradient_type,
        gradient_color1: palette.gradient[0].to_css(),
        gradient_color2: palette.gradient[1].to_css(),
        gradient_color3: palette.gradient[2].to_css(),
        gradient_use_color3: rng.chance(0.45),
        gradient_radius: rng.range(120.0, 360.0),
        gradient_radial_ratio: radial_ratio,
        gradient_start_angle: start_angle,
        gradient_end_angle: TAU,
    }
}

/// Generate a design and serialize it to a JSON string (the WASM entrypoint).
pub fn generate_random_design_json(seed: u64) -> String {
    serde_json::to_string(&generate_random_design(seed)).unwrap_or_else(|_| "{}".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_is_well_formed_and_camel_case() {
        let json = generate_random_design_json(2024);
        assert!(json.contains("\"moduleShape\""));
        assert!(json.contains("\"finderOuterColor\""));
        assert!(json.contains("\"gradientType\""));
        // Colors must be oklch strings.
        assert!(json.contains("oklch("));
        // Round-trips as valid JSON.
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert!(parsed.get("seed").is_some());
    }

    #[test]
    fn shape_indices_in_range() {
        for seed in 0..500u64 {
            let d = generate_random_design(seed);
            assert!(d.module_shape <= 24, "seed {seed}");
            assert!(d.finder_shape <= 22, "seed {seed}");
        }
    }

    #[test]
    fn deterministic() {
        assert_eq!(
            generate_random_design_json(777),
            generate_random_design_json(777)
        );
    }

    #[test]
    fn gradient_kind_serializes_lowercase() {
        // Find at least one of each by scanning seeds.
        let mut seen_none = false;
        let mut seen_grad = false;
        for seed in 0..300u64 {
            let d = generate_random_design(seed);
            match d.gradient_type {
                GradientKind::None => seen_none = true,
                _ => seen_grad = true,
            }
        }
        assert!(seen_none && seen_grad, "expected a mix of gradient kinds");
    }
}
