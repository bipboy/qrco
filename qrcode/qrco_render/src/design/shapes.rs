//! Curated shape selection.
//!
//! The old generator picked module (0–24) and finder (0–22) shapes uniformly,
//! so clashing pairs ("busy decorative module" + "ornate finder") showed up as
//! often as harmonious ones. Here we weight module shapes toward refined forms
//! and then choose a finder from a family that *pairs* with the chosen module.

use super::rng::Rng;

/// Per-index selection weights for module shapes (index = `ModuleShape` value
/// 0..=24). Refined, well-balanced shapes are favored; busy decorative and
/// chaotic shapes are kept rare for a premium feel.
const MODULE_WEIGHTS: [f32; 25] = [
    1.4,  // 0  Square
    0.5,  // 1  SquareOrphans
    1.8,  // 2  RoundedSquare
    0.8,  // 3  RoundedSquareHorizontalBar
    0.8,  // 4  RoundedSquareVerticalBar
    1.6,  // 5  Circle
    0.8,  // 6  CircleOrphans
    0.7,  // 7  DropOrphans
    0.4,  // 8  DropChaosOrphans
    0.5,  // 9  DropRainLeftOrphans
    0.5,  // 10 DropRainRightOrphans
    0.6,  // 11 OctagonOrphans
    0.6,  // 12 PentagonOrphans
    0.6,  // 13 HeptagonOrphans
    0.4,  // 14 StarOrphans
    0.6,  // 15 RhombusOrphans
    0.7,  // 16 HexagonOrphans
    1.7,  // 17 Squircle
    0.8,  // 18 SquircleOrphans
    1.6,  // 19 Classy
    0.35, // 20 HeartOrphans
    0.35, // 21 CrossOrphans
    0.5,  // 22 TriangleOrphans
    0.3,  // 23 SparkleOrphans
    1.5,  // 24 Fluid
];

/// Pick a module shape (0..=24) weighted toward refined forms.
pub(crate) fn pick_module_shape(rng: &mut Rng) -> u8 {
    rng.weighted(&MODULE_WEIGHTS) as u8
}

/// Finder candidates `(shape_index, weight)` that pair well with `module`.
///
/// Finder indices: 0 Square, 1 Circle, 2 RoundedSquare, 3 Octagon, 4 Heptagon,
/// 5 Hexagon, 6 Pentagon, 7 Rhombus, 22 Squircle (8–21 are corner-radius
/// variants of RoundedSquare).
fn finder_candidates(module: u8) -> &'static [(u8, f32)] {
    match module {
        // Plain / orphan squares → square family.
        0 | 1 => &[(0, 3.0), (2, 3.0), (22, 2.0)],
        // Rounded squares & bars → soft square family.
        2 | 3 | 4 => &[(2, 4.0), (22, 3.0), (1, 1.0)],
        // Circles → round family.
        5 | 6 => &[(1, 4.0), (22, 3.0), (2, 1.5)],
        // Drops → soft, rounded finders.
        7 | 8 | 9 | 10 => &[(2, 2.0), (1, 2.0), (22, 2.0)],
        // Octagon.
        11 => &[(3, 3.0), (1, 1.0), (2, 1.0)],
        // Pentagon.
        12 => &[(6, 3.0), (1, 1.0)],
        // Heptagon.
        13 => &[(4, 3.0), (1, 1.0)],
        // Star → calm finder to balance the busy module.
        14 => &[(22, 2.0), (1, 2.0), (7, 1.0)],
        // Rhombus.
        15 => &[(7, 3.0), (0, 1.0)],
        // Hexagon.
        16 => &[(5, 3.0), (1, 1.0)],
        // Squircles → squircle/round family.
        17 | 18 => &[(22, 4.0), (2, 2.0), (1, 2.0)],
        // Classy (connected petals) → soft squares / squircle.
        19 => &[(2, 3.0), (22, 3.0), (1, 2.0)],
        // Decorative (heart/cross/triangle/sparkle) → calm finder.
        20 | 21 | 22 | 23 => &[(1, 3.0), (22, 3.0), (2, 2.0)],
        // Fluid → smooth round family.
        24 => &[(1, 3.0), (22, 3.0), (2, 2.0)],
        _ => &[(2, 1.0)],
    }
}

/// Pick a finder shape compatible with the chosen module shape.
pub(crate) fn pick_finder_shape(rng: &mut Rng, module: u8) -> u8 {
    let candidates = finder_candidates(module);
    let weights: Vec<f32> = candidates.iter().map(|&(_, w)| w).collect();
    candidates[rng.weighted(&weights)].0
}

/// Visual "boldness" of a module shape in `[0, 1]`. Drives how willing the
/// design is to add a gradient (bold shapes can carry vivid sweeps; refined
/// shapes prefer flat, restrained color).
pub(crate) fn module_boldness(module: u8) -> f32 {
    match module {
        0 | 2 | 5 | 17 | 19 => 0.30,    // refined staples
        3 | 4 => 0.42,                  // bars
        1 | 6 | 18 => 0.48,             // orphan variants
        7 | 24 => 0.52,                 // drops / fluid
        11 | 12 | 13 | 15 | 16 => 0.58, // polygons
        8 | 9 | 10 => 0.62,             // chaotic / rain drops
        14 | 20 | 21 | 22 | 23 => 0.78, // decorative
        _ => 0.5,
    }
}

/// Module corner radius, only meaningful for rounded-square family shapes.
/// Emitted unconditionally (harmless for other shapes) with restrained values.
pub(crate) fn module_corner_radius(rng: &mut Rng, module: u8) -> f32 {
    match module {
        2 | 3 | 4 => rng.range(8.0, 16.0), // rounded squares: clearly rounded
        0 => rng.range(0.0, 5.0),          // sharp square: minimal
        _ => rng.range(0.0, 12.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_shape_in_range() {
        let mut rng = Rng::seed(11);
        for _ in 0..5000 {
            assert!(pick_module_shape(&mut rng) <= 24);
        }
    }

    #[test]
    fn finder_shape_valid_for_every_module() {
        for module in 0u8..=24 {
            let mut rng = Rng::seed(module as u64 + 1);
            for _ in 0..200 {
                let f = pick_finder_shape(&mut rng, module);
                assert!(f <= 22, "module {module} produced finder {f}");
            }
        }
    }

    #[test]
    fn boldness_bounded() {
        for module in 0u8..=24 {
            let b = module_boldness(module);
            assert!((0.0..=1.0).contains(&b));
        }
    }
}
