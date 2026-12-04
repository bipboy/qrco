//! Custom finder pattern: a renderer-ready "eye" supplied as parsed SVG paths.
//!
//! The geometry is split into two groups - `frame` (outer) and `eye` (inner) -
//! and normalized into a shared unit box `[0,1]×[0,1]` that maps onto the QR
//! finder canvas (7×7 modules). This keeps the project's two-color finder model
//! intact: `frame` is recolored by [`FinderPatternConfig::color`] and `eye` by
//! [`FinderPatternConfig::inner_color`].
//!
//! This module is renderer-agnostic and free of any SVG-parsing dependency; the
//! "creator" that turns an uploaded SVG into a [`CustomFinderPattern`] lives in
//! [`super::custom_parse`]. The renderer ("consumer") only ever sees this type,
//! so it never knows or cares where a valid custom shape came from.

use serde::{Deserialize, Serialize};
use vello::kurbo::{Affine, BezPath, Vec2};
use vello::peniko::Fill;

use super::geometry::CanvasBox;

/// Winding rule for filling a custom path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FillRule {
    NonZero,
    EvenOdd,
}

impl FillRule {
    /// Maps to the Vello/peniko fill rule.
    pub fn to_peniko(self) -> Fill {
        match self {
            FillRule::NonZero => Fill::NonZero,
            FillRule::EvenOdd => Fill::EvenOdd,
        }
    }

    /// Maps to the SVG `fill-rule` attribute value.
    pub fn as_svg(self) -> &'static str {
        match self {
            FillRule::NonZero => "nonzero",
            FillRule::EvenOdd => "evenodd",
        }
    }
}

/// A single fill path of a custom finder, in normalized unit-box coordinates.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomFinderPath {
    /// SVG path data (only `M`/`L`/`Q`/`C`/`Z`), coordinates in `[0,1]`.
    pub d: String,
    /// Winding rule for this path.
    pub fill_rule: FillRule,
}

/// Which color group a custom path belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomGroup {
    /// Outer frame - recolored by `FinderPatternConfig.color`.
    Frame,
    /// Inner eye - recolored by `FinderPatternConfig.inner_color`.
    Eye,
}

/// A complete custom finder "eye": outer frame + inner eye, normalized into a
/// shared `[0,1]×[0,1]` box. When present on a [`FinderPatternConfig`], it fully
/// replaces the built-in [`super::FinderPatternShape`] geometry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomFinderPattern {
    /// Outer frame paths.
    pub frame: Vec<CustomFinderPath>,
    /// Inner eye paths.
    pub eye: Vec<CustomFinderPath>,
}

impl CustomFinderPattern {
    /// True when there is no geometry to draw at all.
    pub fn is_empty(&self) -> bool {
        self.frame.is_empty() && self.eye.is_empty()
    }

    /// The affine that maps the normalized unit box `[0,1]²` onto a finder
    /// canvas (its square bounding box). Shared by every backend so the raster
    /// (Vello) and vector (SVG) outputs stay pixel-for-pixel consistent.
    pub fn placement(canvas: &CanvasBox) -> Affine {
        let side = canvas.size;
        let top_left = canvas.center - Vec2::new(side / 2.0, side / 2.0);
        Affine::translate(top_left.to_vec2()) * Affine::scale(side)
    }

    /// Yields `(group, placed_path, fill_rule)` for every path, with `placement`
    /// already baked in. Paths that fail to parse are skipped.
    pub fn placed(
        &self,
        canvas: &CanvasBox,
    ) -> impl Iterator<Item = (CustomGroup, BezPath, FillRule)> + '_ {
        let transform = Self::placement(canvas);
        let frame = self
            .frame
            .iter()
            .map(move |p| (CustomGroup::Frame, p, transform));
        let eye = self
            .eye
            .iter()
            .map(move |p| (CustomGroup::Eye, p, transform));
        frame.chain(eye).filter_map(|(group, path, transform)| {
            let mut bez = BezPath::from_svg(&path.d).ok()?;
            bez.apply_affine(transform);
            Some((group, bez, path.fill_rule))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vello::kurbo::Shape;

    fn unit_square_marker() -> CustomFinderPattern {
        CustomFinderPattern {
            frame: vec![CustomFinderPath {
                d: "M 0 0 L 1 0 L 1 1 L 0 1 Z".to_string(),
                fill_rule: FillRule::NonZero,
            }],
            eye: vec![CustomFinderPath {
                d: "M 0.25 0.25 L 0.75 0.25 L 0.75 0.75 L 0.25 0.75 Z".to_string(),
                fill_rule: FillRule::EvenOdd,
            }],
        }
    }

    #[test]
    fn placement_maps_unit_box_onto_canvas() {
        // Canvas centered at (100,100), side 70 → box [65,135]².
        let canvas = CanvasBox::new(100.0, 100.0, 70.0);
        let marker = unit_square_marker();

        let placed: Vec<_> = marker.placed(&canvas).collect();
        assert_eq!(placed.len(), 2);

        let (group, frame, rule) = &placed[0];
        assert_eq!(*group, CustomGroup::Frame);
        assert_eq!(*rule, FillRule::NonZero);
        let bb = frame.bounding_box();
        assert!(
            (bb.x0 - 65.0).abs() < 1e-6 && (bb.y0 - 65.0).abs() < 1e-6,
            "{bb:?}"
        );
        assert!(
            (bb.x1 - 135.0).abs() < 1e-6 && (bb.y1 - 135.0).abs() < 1e-6,
            "{bb:?}"
        );

        let (group, eye, rule) = &placed[1];
        assert_eq!(*group, CustomGroup::Eye);
        assert_eq!(*rule, FillRule::EvenOdd);
        let bb = eye.bounding_box();
        // [0.25,0.75] of a 70-wide box at origin 65 → [82.5, 117.5].
        assert!(
            (bb.x0 - 82.5).abs() < 1e-6 && (bb.x1 - 117.5).abs() < 1e-6,
            "{bb:?}"
        );
    }
}
