//! Creator: turn an uploaded SVG into a renderer-ready [`CustomFinderPattern`].
//!
//! Contract (variant A): the SVG must contain two groups identified by id -
//! `<g id="frame">…</g>` (outer) and `<g id="eye">…</g>` (inner). Each group's
//! descendant paths are flattened (absolute transforms baked in), strokes are
//! converted to filled outlines, and all geometry is normalized into a shared
//! `[0,1]×[0,1]` box (letterboxed, preserving aspect - the finder canvas is
//! square). Colors are intentionally dropped: the frame is recolored by the
//! finder's `color` and the eye by its `inner_color` at render time.
//!
//! The output is a serializable value the caller may store anywhere; the
//! renderer never re-parses SVG.

use serde::{Deserialize, Serialize};
use vello::kurbo::{Affine, BezPath, Join, Point, Shape, Stroke, StrokeOpts, stroke};

use super::custom::{CustomFinderPath, CustomFinderPattern, CustomGroup, FillRule};

/// Upper bounds to keep a single marker cheap and abuse-resistant.
const MAX_INPUT_BYTES: usize = 256 * 1024;
const MAX_PATHS: usize = 256;
const MAX_TOTAL_VERBS: usize = 50_000;
/// Flattening tolerance for stroke→outline, relative to the unit box.
const STROKE_TOLERANCE: f64 = 5e-4;
/// A classified path whose placed bounding box is smaller than this in **both**
/// axes is treated as dust/an outlier from the source art (stray dots, anti-
/// alias slivers) and dropped, so it does not render as a fleck on the finder.
/// `0.015` is ~1/10 of a finder module - below any deliberate detail, but above
/// the speckle left by messy exports. A thin stroke stays (it is long on one
/// axis), only genuinely tiny blobs are removed.
const NOISE_MAX_EXTENT: f64 = 0.015;

/// Why a custom finder SVG could not be turned into geometry.
#[derive(Debug, Clone, PartialEq)]
pub enum MarkerParseError {
    /// Input exceeds [`MAX_INPUT_BYTES`].
    TooLarge,
    /// usvg failed to parse the document.
    InvalidSvg(String),
    /// The required `id="frame"` / `id="eye"` group is missing.
    MissingGroup(&'static str),
    /// The SVG has no usable dimensions to normalize against.
    DegenerateSize,
    /// Parsed, but produced no drawable geometry.
    Empty,
    /// Too many paths or segments.
    TooComplex,
    /// The supplied [`FinderLayout`] is malformed (empty grid or wrong cell
    /// count).
    InvalidLayout,
}

impl std::fmt::Display for MarkerParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MarkerParseError::TooLarge => write!(f, "SVG input is too large"),
            MarkerParseError::InvalidSvg(e) => write!(f, "invalid SVG: {e}"),
            MarkerParseError::MissingGroup(id) => {
                write!(f, "missing required group id=\"{id}\"")
            }
            MarkerParseError::DegenerateSize => write!(f, "SVG has degenerate dimensions"),
            MarkerParseError::Empty => write!(f, "SVG produced no drawable geometry"),
            MarkerParseError::TooComplex => write!(f, "SVG has too many paths or segments"),
            MarkerParseError::InvalidLayout => write!(f, "finder layout is malformed"),
        }
    }
}

impl std::error::Error for MarkerParseError {}

/// Linear map from SVG viewport coordinates into the unit box, letterboxed so
/// the larger side fills `[0,1]` and the smaller side is centered.
#[derive(Clone, Copy)]
struct Normalizer {
    scale: f64,
    off_x: f64,
    off_y: f64,
}

impl Normalizer {
    fn new(width: f64, height: f64) -> Option<Self> {
        let longest = width.max(height);
        if !(longest > 0.0) {
            return None;
        }
        let scale = 1.0 / longest;
        Some(Self {
            scale,
            off_x: (1.0 - width * scale) / 2.0,
            off_y: (1.0 - height * scale) / 2.0,
        })
    }

    fn point(&self, x: f32, y: f32) -> Point {
        Point::new(
            x as f64 * self.scale + self.off_x,
            y as f64 * self.scale + self.off_y,
        )
    }
}

/// Parse an SVG string into a [`CustomFinderPattern`] (variant A: `id="frame"`
/// and `id="eye"` groups).
pub fn parse_finder_svg(svg: &str) -> Result<CustomFinderPattern, MarkerParseError> {
    if svg.len() > MAX_INPUT_BYTES {
        return Err(MarkerParseError::TooLarge);
    }

    let options = usvg::Options::default();
    let tree = usvg::Tree::from_str(svg, &options)
        .map_err(|e| MarkerParseError::InvalidSvg(e.to_string()))?;

    let size = tree.size();
    let norm = Normalizer::new(size.width() as f64, size.height() as f64)
        .ok_or(MarkerParseError::DegenerateSize)?;

    let frame_group =
        find_group(tree.root(), "frame").ok_or(MarkerParseError::MissingGroup("frame"))?;
    let eye_group = find_group(tree.root(), "eye").ok_or(MarkerParseError::MissingGroup("eye"))?;

    let mut budget = Budget::default();
    let frame = finalize(collect_group(frame_group, &norm, &mut budget)?);
    let eye = finalize(collect_group(eye_group, &norm, &mut budget)?);

    let marker = CustomFinderPattern { frame, eye };
    if marker.is_empty() {
        return Err(MarkerParseError::Empty);
    }
    Ok(marker)
}

/// A path collected from an SVG, kept as live geometry (in the unit box) so the
/// classifier can transform and vote on it before it is serialized. `parse_*`
/// converts these straight to [`CustomFinderPath`] via [`finalize`].
struct NormalizedPath {
    bez: BezPath,
    fill_rule: FillRule,
}

/// Serialize collected geometry into renderer-ready [`CustomFinderPath`]s.
fn finalize(paths: Vec<NormalizedPath>) -> Vec<CustomFinderPath> {
    paths
        .into_iter()
        .map(|p| CustomFinderPath {
            d: p.bez.to_svg(),
            fill_rule: p.fill_rule,
        })
        .collect()
}

#[derive(Default)]
struct Budget {
    paths: usize,
    verbs: usize,
}

impl Budget {
    fn charge(&mut self, verbs: usize) -> Result<(), MarkerParseError> {
        self.paths += 1;
        self.verbs += verbs;
        if self.paths > MAX_PATHS || self.verbs > MAX_TOTAL_VERBS {
            return Err(MarkerParseError::TooComplex);
        }
        Ok(())
    }
}

/// Depth-first search for a group with the given id.
fn find_group<'a>(group: &'a usvg::Group, id: &str) -> Option<&'a usvg::Group> {
    for node in group.children() {
        if let usvg::Node::Group(g) = node {
            if g.id() == id {
                return Some(g);
            }
            if let Some(found) = find_group(g, id) {
                return Some(found);
            }
        }
    }
    None
}

/// Collect every descendant path of a group as normalized geometry.
fn collect_group(
    group: &usvg::Group,
    norm: &Normalizer,
    budget: &mut Budget,
) -> Result<Vec<NormalizedPath>, MarkerParseError> {
    let mut out = Vec::new();
    collect_node_paths(group, norm, budget, &mut out)?;
    Ok(out)
}

fn collect_node_paths(
    group: &usvg::Group,
    norm: &Normalizer,
    budget: &mut Budget,
    out: &mut Vec<NormalizedPath>,
) -> Result<(), MarkerParseError> {
    for node in group.children() {
        match node {
            usvg::Node::Group(g) => collect_node_paths(g, norm, budget, out)?,
            usvg::Node::Path(path) => emit_path(path, norm, budget, out)?,
            // Images/text are not supported in path-only markers; ignored.
            _ => {}
        }
    }
    Ok(())
}

/// Convert a single usvg path into one or two normalized paths (fill and/or
/// stroke-as-outline) and push them to `out`.
fn emit_path(
    path: &usvg::Path,
    norm: &Normalizer,
    budget: &mut Budget,
    out: &mut Vec<NormalizedPath>,
) -> Result<(), MarkerParseError> {
    // Bake the absolute transform into the geometry, then read it back as a
    // normalized kurbo path.
    let Some(abs) = path.data().clone().transform(path.abs_transform()) else {
        return Ok(());
    };

    let mut bez = BezPath::new();
    let mut verbs = 0usize;
    for seg in abs.segments() {
        verbs += 1;
        match seg {
            usvg::tiny_skia_path::PathSegment::MoveTo(p) => bez.move_to(norm.point(p.x, p.y)),
            usvg::tiny_skia_path::PathSegment::LineTo(p) => bez.line_to(norm.point(p.x, p.y)),
            usvg::tiny_skia_path::PathSegment::QuadTo(c, p) => {
                bez.quad_to(norm.point(c.x, c.y), norm.point(p.x, p.y))
            }
            usvg::tiny_skia_path::PathSegment::CubicTo(c1, c2, p) => bez.curve_to(
                norm.point(c1.x, c1.y),
                norm.point(c2.x, c2.y),
                norm.point(p.x, p.y),
            ),
            usvg::tiny_skia_path::PathSegment::Close => bez.close_path(),
        }
    }
    if bez.elements().is_empty() {
        return Ok(());
    }

    // Fill contribution (keep the source winding rule).
    if let Some(fill) = path.fill() {
        budget.charge(verbs)?;
        let rule = match fill.rule() {
            usvg::FillRule::NonZero => FillRule::NonZero,
            usvg::FillRule::EvenOdd => FillRule::EvenOdd,
        };
        out.push(NormalizedPath {
            bez: bez.clone(),
            fill_rule: rule,
        });
    }

    // Stroke contribution → filled outline so both backends downscale reliably
    // (mirrors how the built-in finder ring is handled in `lib.rs`).
    if let Some(s) = path.stroke() {
        let width = s.width().get() as f64 * norm.scale;
        if width > 0.0 {
            let style = Stroke::new(width).with_join(Join::Miter);
            let outline = stroke(&bez, &style, &StrokeOpts::default(), STROKE_TOLERANCE);
            if !outline.elements().is_empty() {
                budget.charge(outline.elements().len())?;
                out.push(NormalizedPath {
                    bez: outline,
                    fill_rule: FillRule::NonZero,
                });
            }
        }
    }

    Ok(())
}

// ===== Variant B: classification by zone voting =====

/// Which finder zone a grid cell belongs to. Only `Frame` and `Eye` cells cast
/// votes; `Neutral` cells (the quiet ring between frame and eye) are ignored so
/// a path that merely brushes the gap is not pulled into the wrong group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Zone {
    /// Outer frame - recolored by `FinderPatternConfig.color`.
    Frame,
    /// Inner eye - recolored by `FinderPatternConfig.inner_color`.
    Eye,
    /// Quiet zone; casts no vote.
    Neutral,
}

/// Zone masks over the finder canvas, used by [`classify_finder_svg`] to assign
/// uploaded paths to the `frame` or `eye` group.
///
/// The canvas is a `grid × grid` lattice over the unit box `[0,1]²`. Each path
/// is tested against the center of all `grid²` cells; whichever voting zone
/// (frame vs eye) collects more hits wins, with ties going to `Frame`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinderLayout {
    /// Number of cells per side (standard finder = 21, i.e. each of the 7 QR
    /// finder modules split into 3 sub-cells for finer sampling).
    pub grid: usize,
    /// Zone for each cell, row-major, length `grid * grid`.
    pub zones: Vec<Zone>,
}

impl Default for FinderLayout {
    fn default() -> Self {
        Self::standard()
    }
}

impl FinderLayout {
    /// The canonical QR finder layout at **sub-module resolution**: a 21×21
    /// lattice (each of the 7 finder modules split into 3) whose outer rings are
    /// the frame, whose center 9×9 block is the eye, and with only a thin
    /// single-cell neutral ring between them.
    ///
    /// ```text
    /// ← 21 cells →
    /// frame : rings 0‑4   → [0,    5/21] = [0,    0.238]
    /// neutral: ring  5    → [5/21, 6/21] = [0.238, 0.286]   (casts no vote)
    /// eye    : rings 6‑10 → [6/21,15/21] = [0.286, 0.714]   (9×9 center)
    /// ```
    ///
    /// The fine grid lets classification follow the real artwork geometry
    /// instead of snapping to coarse 7×7 module intersections (which pulled
    /// boundary paths into the wrong group), while the thin neutral band keeps
    /// the frame/eye split tight against the true separator. The eye block stays
    /// at the standard finder extent `[2/7, 5/7]`, so scannability is unchanged.
    pub fn standard() -> Self {
        Self::concentric(21, 5, 1)
    }

    /// Build a concentric finder layout on a `grid×grid` lattice: the outermost
    /// `frame_rings` rings are [`Zone::Frame`], the next `neutral_rings` rings
    /// are [`Zone::Neutral`] (cast no vote), and everything further toward the
    /// center is [`Zone::Eye`]. "Ring `r`" of a cell is its Chebyshev distance
    /// to the nearest edge: `min(row, col, last-row, last-col)`.
    ///
    /// `concentric(7, 1, 1)` reproduces the textbook 7×7 finder (outer ring =
    /// frame, next ring = separator/neutral, center 3×3 = eye).
    pub fn concentric(grid: usize, frame_rings: usize, neutral_rings: usize) -> Self {
        let last = grid.saturating_sub(1);
        let neutral_end = frame_rings.saturating_add(neutral_rings);
        let mut zones = Vec::with_capacity(grid * grid);
        for row in 0..grid {
            for col in 0..grid {
                let ring = row.min(col).min(last - row).min(last - col);
                let zone = if ring < frame_rings {
                    Zone::Frame
                } else if ring < neutral_end {
                    Zone::Neutral
                } else {
                    Zone::Eye
                };
                zones.push(zone);
            }
        }
        Self { grid, zones }
    }

    fn is_valid(&self) -> bool {
        self.grid > 0 && self.zones.len() == self.grid * self.grid
    }

    fn zone_at(&self, row: usize, col: usize) -> Zone {
        self.zones[row * self.grid + col]
    }
}

/// Creator (variant B): turn an uploaded SVG into a [`CustomFinderPattern`] by
/// **automatic classification**, with no manual id tagging required.
///
/// Pipeline:
/// 1. The SVG is letterboxed into the unit box `[0,1]²` (same normalization as
///    [`parse_finder_svg`]).
/// 2. `user_transform` - an [`Affine`] expressed in unit-box coordinates - is
///    applied on top. Identity means "the SVG fills the whole finder grid"; the
///    editor produces this transform as the user nudges, scales, and rotates
///    the artwork over the grid overlay.
/// 3. Each resulting path votes by testing the center of every layout cell with
///    a fill-rule-aware winding test. The path joins the voting zone (frame or
///    eye) with the most hits; ties go to the frame. A path with no votes is
///    kept too - assigned by its bounding-box center - as long as it overlaps
///    the canvas; only paths entirely off the canvas are dropped.
///
/// An **empty** result (`CustomFinderPattern::is_empty`) is a valid signal that
/// nothing landed on the canvas - i.e. the artwork is not yet positioned. The
/// caller should treat that as "not in place" rather than an error.
pub fn classify_finder_svg(
    svg: &str,
    user_transform: Affine,
    layout: &FinderLayout,
) -> Result<CustomFinderPattern, MarkerParseError> {
    if svg.len() > MAX_INPUT_BYTES {
        return Err(MarkerParseError::TooLarge);
    }
    if !layout.is_valid() {
        return Err(MarkerParseError::InvalidLayout);
    }

    let options = usvg::Options::default();
    let tree = usvg::Tree::from_str(svg, &options)
        .map_err(|e| MarkerParseError::InvalidSvg(e.to_string()))?;

    let size = tree.size();
    let norm = Normalizer::new(size.width() as f64, size.height() as f64)
        .ok_or(MarkerParseError::DegenerateSize)?;

    let mut budget = Budget::default();
    let paths = collect_group(tree.root(), &norm, &mut budget)?;

    let mut frame = Vec::new();
    let mut eye = Vec::new();
    for path in paths {
        let mut bez = path.bez;
        bez.apply_affine(user_transform);
        // Drop dust: paths that are tiny on both axes are stray specks from the
        // source artwork, not real geometry, and would render as flecks around
        // the finder. A thin line survives (large on one axis); only true blobs
        // of negligible size are removed.
        let bb = bez.bounding_box();
        if bb.width() < NOISE_MAX_EXTENT && bb.height() < NOISE_MAX_EXTENT {
            continue;
        }
        match classify_path(&bez, path.fill_rule, layout) {
            Some(CustomGroup::Frame) => frame.push(NormalizedPath {
                bez,
                fill_rule: path.fill_rule,
            }),
            Some(CustomGroup::Eye) => eye.push(NormalizedPath {
                bez,
                fill_rule: path.fill_rule,
            }),
            // No votes anywhere - the path missed the canvas; drop it.
            None => {}
        }
    }

    // Empty is intentional: it signals "not positioned", not a hard error.
    Ok(CustomFinderPattern {
        frame: finalize(frame),
        eye: finalize(eye),
    })
}

/// Vote a single (already transformed) path into a zone, or `None` only when it
/// lies entirely off the canvas.
///
/// The `grid²` cell-center samples decide **frame vs eye** for paths that span
/// the canvas. But a fine detail path can sit *on* the canvas yet between every
/// sample point - those must still be kept (dropping them silently loses
/// geometry on detailed artwork). So a zero-vote path is dropped only if its
/// bounding box misses the unit box; otherwise it is kept and assigned by where
/// its bounding-box center falls.
fn classify_path(bez: &BezPath, rule: FillRule, layout: &FinderLayout) -> Option<CustomGroup> {
    let step = 1.0 / layout.grid as f64;
    let mut frame_hits = 0i32;
    let mut eye_hits = 0i32;

    for row in 0..layout.grid {
        for col in 0..layout.grid {
            let zone = layout.zone_at(row, col);
            if zone == Zone::Neutral {
                continue;
            }
            let center = Point::new((col as f64 + 0.5) * step, (row as f64 + 0.5) * step);
            let winding = bez.winding(center);
            let inside = match rule {
                FillRule::NonZero => winding != 0,
                FillRule::EvenOdd => winding % 2 != 0,
            };
            if inside {
                match zone {
                    Zone::Frame => frame_hits += 1,
                    Zone::Eye => eye_hits += 1,
                    Zone::Neutral => {}
                }
            }
        }
    }

    if frame_hits > 0 || eye_hits > 0 {
        return Some(if eye_hits > frame_hits {
            CustomGroup::Eye
        } else {
            CustomGroup::Frame
        });
    }

    // Zero votes: keep iff the path overlaps the unit box, then assign by its
    // bounding-box center. Fully off-canvas paths (e.g. dragged away) are the
    // only ones dropped - that drives the "not in place" empty signal.
    let bb = bez.bounding_box();
    let on_canvas = bb.x1 >= 0.0 && bb.x0 <= 1.0 && bb.y1 >= 0.0 && bb.y0 <= 1.0;
    if !on_canvas {
        return None;
    }
    let cx = (bb.x0 + bb.x1) * 0.5;
    let cy = (bb.y0 + bb.y1) * 0.5;
    Some(point_group(layout, cx, cy))
}

/// Frame/eye group for a unit-box point, used to place zero-vote-but-on-canvas
/// paths. Neutral cells resolve to the frame.
fn point_group(layout: &FinderLayout, x: f64, y: f64) -> CustomGroup {
    let last = layout.grid - 1;
    let clamp = |v: f64| -> usize {
        let idx = (v * layout.grid as f64).floor();
        (idx.max(0.0) as usize).min(last)
    };
    match layout.zone_at(clamp(y), clamp(x)) {
        Zone::Eye => CustomGroup::Eye,
        Zone::Frame | Zone::Neutral => CustomGroup::Frame,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vello::kurbo::{BezPath, Shape};

    const SVG: &str = r#"<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
        <g id="frame"><rect x="0" y="0" width="100" height="100" fill="black"/></g>
        <g id="eye"><rect x="30" y="30" width="40" height="40" fill="black"/></g>
    </svg>"#;

    #[test]
    fn parses_frame_and_eye() {
        let marker = parse_finder_svg(SVG).expect("parse");
        assert_eq!(marker.frame.len(), 1, "one frame path");
        assert_eq!(marker.eye.len(), 1, "one eye path");

        // The frame fills the whole square viewBox → normalized to the unit box.
        let frame = BezPath::from_svg(&marker.frame[0].d).expect("frame d");
        let bb = frame.bounding_box();
        assert!(
            bb.x0.abs() < 1e-6 && bb.y0.abs() < 1e-6,
            "frame origin {bb:?}"
        );
        assert!(
            (bb.x1 - 1.0).abs() < 1e-6 && (bb.y1 - 1.0).abs() < 1e-6,
            "frame extent {bb:?}"
        );

        // The eye is the centered 40×40 region → [0.3, 0.7] in the unit box.
        let eye = BezPath::from_svg(&marker.eye[0].d).expect("eye d");
        let bb = eye.bounding_box();
        assert!((bb.x0 - 0.3).abs() < 1e-6, "eye x0 {bb:?}");
        assert!((bb.x1 - 0.7).abs() < 1e-6, "eye x1 {bb:?}");
    }

    #[test]
    fn letterboxes_non_square() {
        // A 200×100 viewBox: width fills [0,1], height is centered in [0.25,0.75].
        let svg = r#"<svg viewBox="0 0 200 100" xmlns="http://www.w3.org/2000/svg">
            <g id="frame"><rect x="0" y="0" width="200" height="100" fill="black"/></g>
            <g id="eye"><rect x="0" y="0" width="1" height="1" fill="black"/></g>
        </svg>"#;
        let marker = parse_finder_svg(svg).expect("parse");
        let bb = BezPath::from_svg(&marker.frame[0].d)
            .unwrap()
            .bounding_box();
        assert!(bb.x0.abs() < 1e-6 && (bb.x1 - 1.0).abs() < 1e-6, "x {bb:?}");
        assert!(
            (bb.y0 - 0.25).abs() < 1e-6 && (bb.y1 - 0.75).abs() < 1e-6,
            "y {bb:?}"
        );
    }

    #[test]
    fn missing_group_errors() {
        let svg = r#"<svg viewBox="0 0 10 10" xmlns="http://www.w3.org/2000/svg">
            <g id="frame"><rect x="0" y="0" width="10" height="10" fill="black"/></g>
        </svg>"#;
        assert_eq!(
            parse_finder_svg(svg),
            Err(MarkerParseError::MissingGroup("eye"))
        );
    }

    #[test]
    fn rejects_oversized_input() {
        let big = format!("<svg>{}</svg>", "x".repeat(MAX_INPUT_BYTES));
        assert_eq!(parse_finder_svg(&big), Err(MarkerParseError::TooLarge));
    }

    // ===== Variant B: classification =====

    use vello::kurbo::Affine;

    /// A ring: outer square with a centered square hole (even-odd), filling the
    /// whole square viewBox.
    const RING: &str = r#"<svg viewBox="0 0 70 70" xmlns="http://www.w3.org/2000/svg">
        <path d="M0 0 H70 V70 H0 Z M10 10 H60 V60 H10 Z" fill="black" fill-rule="evenodd"/>
    </svg>"#;

    /// A centered pupil that lands squarely on the 3×3 eye block.
    const PUPIL: &str = r#"<svg viewBox="0 0 70 70" xmlns="http://www.w3.org/2000/svg">
        <rect x="20" y="20" width="30" height="30" fill="black"/>
    </svg>"#;

    /// A solid square that fills the entire canvas.
    const FULL: &str = r#"<svg viewBox="0 0 70 70" xmlns="http://www.w3.org/2000/svg">
        <rect x="0" y="0" width="70" height="70" fill="black"/>
    </svg>"#;

    #[test]
    fn ring_votes_frame() {
        let p = classify_finder_svg(RING, Affine::IDENTITY, &FinderLayout::standard()).expect("ok");
        assert!(!p.frame.is_empty(), "ring should land on the frame");
        assert!(p.eye.is_empty(), "ring hole leaves the eye empty");
    }

    #[test]
    fn pupil_votes_eye() {
        let p =
            classify_finder_svg(PUPIL, Affine::IDENTITY, &FinderLayout::standard()).expect("ok");
        assert!(!p.eye.is_empty(), "centered pupil should land on the eye");
        assert!(p.frame.is_empty(), "pupil does not reach the frame");
    }

    #[test]
    fn rotation_is_applied_and_keeps_eye() {
        // Rotate the centered pupil 45° about the canvas center: it stays an eye,
        // proving the user transform is honored before voting.
        let pi = std::f64::consts::PI;
        let t = Affine::translate((0.5, 0.5))
            * Affine::rotate(pi / 4.0)
            * Affine::translate((-0.5, -0.5));
        let p = classify_finder_svg(PUPIL, t, &FinderLayout::standard()).expect("ok");
        assert!(!p.eye.is_empty(), "rotated pupil is still an eye");
        assert!(p.frame.is_empty());
    }

    #[test]
    fn transform_off_canvas_is_empty() {
        // Translate the artwork well outside the unit box: nothing votes, so the
        // result is the "not in place" empty signal (and not an error).
        let t = Affine::translate((5.0, 5.0));
        let p = classify_finder_svg(PUPIL, t, &FinderLayout::standard()).expect("ok");
        assert!(p.is_empty(), "off-canvas artwork yields an empty pattern");
    }

    #[test]
    fn keeps_on_canvas_detail_path_that_misses_sample_centers() {
        // A tiny 2% square at ~(0.28–0.30) falls between the 21×21 cell centers
        // (1/21 ≈ 0.0476 apart, nearest centers at 0.262 and 0.310), so it
        // collects zero votes - but it is on the canvas and must be kept (this is
        // the regression for detailed artwork losing fine paths).
        let svg = r#"<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
            <rect x="28" y="28" width="2" height="2" fill="black"/>
        </svg>"#;
        let p = classify_finder_svg(svg, Affine::IDENTITY, &FinderLayout::standard()).expect("ok");
        assert!(
            !p.is_empty(),
            "on-canvas detail path must be kept, not dropped"
        );
        assert_eq!(
            p.frame.len() + p.eye.len(),
            1,
            "the single detail path survives"
        );
    }

    #[test]
    fn contested_path_ties_to_frame() {
        // A 2×2 layout with frame/eye on opposite diagonals; a full-canvas square
        // hits 2 frame and 2 eye cells → a tie, which resolves to frame.
        let layout = FinderLayout {
            grid: 2,
            zones: vec![Zone::Frame, Zone::Eye, Zone::Eye, Zone::Frame],
        };
        let p = classify_finder_svg(FULL, Affine::IDENTITY, &layout).expect("ok");
        assert!(!p.frame.is_empty(), "ties go to the frame");
        assert!(p.eye.is_empty());
    }

    #[test]
    fn drops_noise_specks_but_keeps_real_shape() {
        // A big centered eye blob plus a tiny dust speck off to the side. The
        // speck is below the noise floor on both axes and must be dropped, while
        // the real shape survives.
        let svg = r#"<svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
            <rect x="30" y="30" width="40" height="40" fill="black"/>
            <rect x="6" y="6" width="1" height="1" fill="black"/>
        </svg>"#;
        let p = classify_finder_svg(svg, Affine::IDENTITY, &FinderLayout::standard()).expect("ok");
        assert_eq!(
            p.frame.len() + p.eye.len(),
            1,
            "the dust speck must be dropped, only the real shape kept"
        );
        assert!(!p.eye.is_empty(), "the centered blob lands on the eye");
    }

    #[test]
    fn rejects_malformed_layout() {
        let bad = FinderLayout {
            grid: 3,
            zones: vec![Zone::Frame],
        };
        assert_eq!(
            classify_finder_svg(FULL, Affine::IDENTITY, &bad),
            Err(MarkerParseError::InvalidLayout)
        );
    }

    #[test]
    fn concentric_reproduces_textbook_7x7() {
        // The old hand-rolled standard: perimeter frame, center 3×3 eye, one
        // neutral ring between.
        let l = FinderLayout::concentric(7, 1, 1);
        assert_eq!(l.grid, 7);
        // Corner + edge midpoint are frame; the ring just inside is neutral; the
        // center is eye.
        assert_eq!(l.zone_at(0, 0), Zone::Frame);
        assert_eq!(l.zone_at(0, 3), Zone::Frame);
        assert_eq!(l.zone_at(1, 1), Zone::Neutral);
        assert_eq!(l.zone_at(3, 3), Zone::Eye);
        assert_eq!(l.zone_at(2, 2), Zone::Eye);
    }

    #[test]
    fn standard_is_21x21_with_thin_neutral_and_standard_eye() {
        let l = FinderLayout::standard();
        assert_eq!(l.grid, 21);
        assert!(l.is_valid());
        // Thin neutral: exactly one ring (index 5 and its mirror 15) per side.
        assert_eq!(l.zone_at(5, 5), Zone::Neutral);
        assert_eq!(l.zone_at(4, 4), Zone::Frame);
        // Eye block is the standard [2/7, 5/7] center = indices 6..=14.
        assert_eq!(l.zone_at(6, 6), Zone::Eye);
        assert_eq!(l.zone_at(10, 10), Zone::Eye);
        assert_eq!(l.zone_at(14, 14), Zone::Eye);
        // Just outside the eye on the diagonal is neutral, then frame.
        assert_eq!(l.zone_at(15, 15), Zone::Neutral);
        assert_eq!(l.zone_at(16, 16), Zone::Frame);
    }
}
