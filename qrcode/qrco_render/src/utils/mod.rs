use std::path::{Path, PathBuf};

use qrco_core::QrCode;
use vello::kurbo::{Affine, BezPath, Point, Vec2};

use crate::QrcoRenderImageFormat;

/// Get adjacent group of modules
///
/// args:
/// - qr_code: &QrCode - QR code
/// - row: i32 - row index
/// - col: i32 - column index
///
/// returns:
/// - Vec<(i32, i32)> - adjacent group of modules
pub fn get_adjacent_group(qr_code: &QrCode, row: i32, col: i32) -> Vec<(i32, i32)> {
    let mut group = Vec::new();
    let mut visited = vec![vec![false; qr_code.size() as usize]; qr_code.size() as usize];

    dfs(qr_code, row, col, &mut visited, &mut group);

    group
}

fn dfs(
    qr_code: &QrCode,
    row: i32,
    col: i32,
    visited: &mut Vec<Vec<bool>>,
    group: &mut Vec<(i32, i32)>,
) {
    if row < 0
        || row >= qr_code.size() as i32
        || col < 0
        || col >= qr_code.size() as i32
        || visited[col as usize][row as usize]
    {
        return;
    }

    visited[col as usize][row as usize] = true;

    if qr_code.get_module(row as i32, col as i32) {
        group.push((row as i32, col as i32));

        let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        for (dr, dc) in directions.iter() {
            let r = row + dr; // next X
            let c = col + dc; // next Y
            dfs(qr_code, r, c, visited, group);
        }
    }
}

/// Get horizontal adjacent group of modules
///
/// args:
/// - qr_code: &QrCode - QR code
/// - row: i32 - row index
/// - col: i32 - column index
///
/// returns:
/// - Vec<(i32, i32)> - horizontal adjacent group of modules
pub fn get_horizontal_adjacent_group(qr_code: &QrCode, row: i32, col: i32) -> Vec<(i32, i32)> {
    let mut group = Vec::new();
    let mut visited = vec![vec![false; qr_code.size() as usize]; qr_code.size() as usize];

    dfs_horizontal(qr_code, row, col, &mut visited, &mut group);

    group
}

fn dfs_horizontal(
    qr_code: &QrCode,
    row: i32,
    col: i32,
    visited: &mut Vec<Vec<bool>>,
    group: &mut Vec<(i32, i32)>,
) {
    if row < 0
        || row >= qr_code.size() as i32
        || col < 0
        || col >= qr_code.size() as i32
        || visited[row as usize][col as usize]
    {
        return;
    }

    visited[row as usize][col as usize] = true;

    if qr_code.get_module(row as i32, col as i32) {
        group.push((row as i32, col as i32));

        let directions = [(0, -1), (0, 1)];

        for (dr, dc) in directions.iter() {
            let r = row + dr;
            let c = col + dc;
            dfs_horizontal(qr_code, r, c, visited, group);
        }
    }
}

/// Adjacent - it is a module that has at least one active neighbor
///
/// args:
/// - qr_code: &QrCode - QR code
/// - row: i32 - row index
/// - col: i32 - column index
///
/// returns:
/// - bool - true if the module is adjacent, false otherwise
pub fn is_adjacent(qr_code: &QrCode, row: i32, col: i32) -> bool {
    let size = qr_code.size();
    let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    for (dr, dc) in directions.iter() {
        let r = row + dr;
        let c = col + dc;

        if r >= 0 && r < size && c >= 0 && c < size {
            if qr_code.get_module(r, c) {
                return true;
            }
        }
    }

    false
}

/// Function
pub fn bez_path_drawing(figure: &[(i32, i32)], scale: f64, border: f64) -> BezPath {
    if figure.is_empty() {
        return BezPath::new();
    }

    let mut path = BezPath::new();

    for point in figure.iter() {
        path.move_to(Point::new(
            (point.0 as f64 * scale) + border * scale,
            (point.1 as f64 * scale) + border * scale,
        ));
        path.line_to(Point::new(
            (point.0 as f64 + 1.0) * scale + border * scale,
            point.1 as f64 * scale + border * scale,
        ));
        path.line_to(Point::new(
            (point.0 as f64 + 1.0) * scale + border * scale,
            (point.1 as f64 + 1.0) * scale + border * scale,
        ));
        path.line_to(Point::new(
            point.0 as f64 * scale + border * scale,
            (point.1 as f64 + 1.0) * scale + border * scale,
        ));
    }

    path.close_path();
    path
}

pub fn get_radii_from_neighbors(
    neighbors: Option<[bool; 4]>,
    corner_radius: f64,
) -> (f64, f64, f64, f64) {
    if let Some([left_neighbor, top_neighbor, right_neighbor, bottom_neighbor]) = neighbors {
        (
            if !top_neighbor && !left_neighbor {
                corner_radius
            } else {
                0.0
            },
            if !top_neighbor && !right_neighbor {
                corner_radius
            } else {
                0.0
            },
            if !bottom_neighbor && !right_neighbor {
                corner_radius
            } else {
                0.0
            },
            if !bottom_neighbor && !left_neighbor {
                corner_radius
            } else {
                0.0
            },
        )
    } else {
        (0.0, 0.0, 0.0, 0.0)
    }
}

pub fn create_regular_polygon_path(
    center_x: f64,
    center_y: f64,
    radius: f64,
    sides: u32,
) -> BezPath {
    let mut path = BezPath::new();
    if radius <= 0.0 || sides < 3 {
        return path;
    }

    let mut points: Vec<Point> = Vec::with_capacity(sides as usize);
    for i in 0..sides {
        // 2π / sides is the angle between adjacent vertices (confirm variation).
        let angle = (i as f64) * 2.0 * std::f64::consts::PI / (sides as f64);
        points.push(Point::new(
            center_x + radius * angle.cos(),
            center_y + radius * angle.sin(),
        ));
    }

    if points.is_empty() {
        return path;
    }

    path.move_to(points[0]);

    for i in 0..sides {
        let next_idx = ((i + 1) % sides) as usize;
        let next_point = points[next_idx];
        path.line_to(next_point);
    }

    path.close_path();
    path
}

pub fn create_octagon_path(center_x: f64, center_y: f64, radius: f64) -> BezPath {
    create_regular_polygon_path(center_x, center_y, radius, 8)
}

pub fn create_hexagon_path(center_x: f64, center_y: f64, radius: f64) -> BezPath {
    create_regular_polygon_path(center_x, center_y, radius, 6)
}

pub fn create_pentagon_path(center_x: f64, center_y: f64, radius: f64) -> BezPath {
    create_regular_polygon_path(center_x, center_y, radius, 5)
}

pub fn create_heptagon_path(center_x: f64, center_y: f64, radius: f64) -> BezPath {
    create_regular_polygon_path(center_x, center_y, radius, 7)
}

pub fn create_rhombus_path(center_x: f64, center_y: f64, radius: f64) -> BezPath {
    create_regular_polygon_path(center_x, center_y, radius, 4)
}

/// Build a closed superellipse (squircle) path centred at `(center_x, center_y)`.
///
/// The curve satisfies `|x/r|^n + |y/r|^n = 1`. `exponent` = `n` controls the
/// corner fullness: `2.0` is a circle, larger values approach a square
/// (`~4.0` gives the familiar "squircle"). The outline is approximated by
/// `samples` straight segments - at QR render resolutions this reads as smooth.
pub fn create_superellipse_path(
    center_x: f64,
    center_y: f64,
    radius: f64,
    exponent: f64,
    samples: u32,
) -> BezPath {
    let mut path = BezPath::new();
    if radius <= 0.0 || samples < 4 || exponent <= 0.0 {
        return path;
    }

    let inv = 2.0 / exponent;
    let point_at = |t: f64| -> Point {
        let (st, ct) = t.sin_cos();
        // sign-preserving power keeps the four quadrants symmetric and avoids
        // NaNs at the axis crossings (signum(0.0) == 0.0).
        let x = ct.signum() * ct.abs().powf(inv) * radius;
        let y = st.signum() * st.abs().powf(inv) * radius;
        Point::new(center_x + x, center_y + y)
    };

    path.move_to(point_at(0.0));
    for i in 1..samples {
        let t = (i as f64) * 2.0 * std::f64::consts::PI / (samples as f64);
        path.line_to(point_at(t));
    }
    path.close_path();
    path
}

pub fn create_star_path(center: Point, n: usize, outer: f64) -> BezPath {
    let mut path = BezPath::new();
    let inner_radius_for_shape = outer * 0.45;

    let start_angle = -std::f64::consts::FRAC_PI_2; // -PI/2 radians = -90 degrees (up).

    path.move_to(center + outer * Vec2::from_angle(start_angle));

    for i in 1..n * 2 {
        let current_angle = start_angle + i as f64 * std::f64::consts::PI / n as f64;
        let radius = if i % 2 == 0 {
            outer
        } else {
            inner_radius_for_shape
        };

        path.line_to(center + radius * Vec2::from_angle(current_angle));
    }

    path.close_path();

    path
}

/// Build a closed heart path whose bounding box is centred on `center` and
/// fits within a `2 * radius` square (the wider dimension maps to `2 * radius`).
///
/// Uses the classic parametric heart `x = 16 sin³t`,
/// `y = 13 cos t − 5 cos 2t − 2 cos 3t − cos 4t`, sampled into a polyline. The
/// `y` axis is negated so the cusp sits at the top and the point at the bottom
/// in screen (y-down) coordinates.
pub fn create_heart_path(center: Point, radius: f64, samples: u32) -> BezPath {
    let mut path = BezPath::new();
    if radius <= 0.0 || samples < 8 {
        return path;
    }

    let n = samples as usize;
    let mut pts: Vec<(f64, f64)> = Vec::with_capacity(n);
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for i in 0..n {
        let t = (i as f64) * 2.0 * std::f64::consts::PI / (n as f64);
        let x = 16.0 * t.sin().powi(3);
        let y = -(13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos());
        pts.push((x, y));
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }

    let raw_w = max_x - min_x;
    let raw_h = max_y - min_y;
    let scale = (2.0 * radius) / raw_w.max(raw_h);
    let raw_cx = (min_x + max_x) / 2.0;
    let raw_cy = (min_y + max_y) / 2.0;

    for (i, (x, y)) in pts.iter().enumerate() {
        let px = center.x + (x - raw_cx) * scale;
        let py = center.y + (y - raw_cy) * scale;
        if i == 0 {
            path.move_to((px, py));
        } else {
            path.line_to((px, py));
        }
    }
    path.close_path();
    path
}

pub fn compute_filename(out_dir: &str, format: QrcoRenderImageFormat) -> PathBuf {
    let cargo_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out_dir = cargo_dir.join(out_dir);

    println!("{:?}", &out_dir);

    out_dir.with_extension(format.to_string())
}

pub fn create_regular_polygon_path_rotated(
    center_x: f64,
    center_y: f64,
    radius: f64,
    sides: u32,
    rotation: f64,
) -> BezPath {
    let mut path = BezPath::new();
    if radius <= 0.0 || sides < 3 {
        return path;
    }

    let mut points: Vec<Point> = Vec::with_capacity(sides as usize);
    for i in 0..sides {
        let angle = (i as f64) * 2.0 * std::f64::consts::PI / (sides as f64) + rotation;
        points.push(Point::new(
            center_x + radius * angle.cos(),
            center_y + radius * angle.sin(),
        ));
    }

    if points.is_empty() {
        return path;
    }

    path.move_to(points[0]);

    for i in 0..sides {
        let next_idx = ((i + 1) % sides) as usize;
        let next_point = points[next_idx];
        path.line_to(next_point);
    }

    path.close_path();
    path
}

/// Re-centre a finder pattern's `outer` ring and `inner` ball so the **stroked**
/// outer outline is centred on `target`.
///
/// Re-centring on the raw vertex bounding box is not enough for polygons with a
/// sharp vertex (pentagon, heptagon, rhombus): a mitre join extends that vertex
/// well past the centreline, while the opposite (flat) side only grows by half
/// the stroke width. The result still reads as shifted toward the pointed side.
/// By outlining the stroke with the same join the renderer uses and centring on
/// that true bbox, the visible ring sits dead-centre in its cell. The same
/// translation is applied to `inner` so the ball stays concentric.
pub fn recenter_stroked_finder_parts(
    outer: BezPath,
    inner: BezPath,
    stroke_width: f64,
    target: Point,
) -> (BezPath, BezPath) {
    use vello::kurbo::{Join, Shape, Stroke, StrokeOpts, stroke};

    if outer.is_empty() || stroke_width <= 0.0 {
        return (outer, inner);
    }
    let style = Stroke::new(stroke_width).with_join(Join::Miter);
    let outlined = stroke(
        outer.elements().iter().copied(),
        &style,
        &StrokeOpts::default(),
        0.1,
    );
    let bbox = outlined.bounding_box();
    let dx = target.x - (bbox.x0 + bbox.x1) / 2.0;
    let dy = target.y - (bbox.y0 + bbox.y1) / 2.0;
    let t = Affine::translate((dx, dy));
    (t * outer, t * inner)
}

/// Creates a drop-shaped path.
/// It has a sharp top and a smooth semicircular bottom.
pub fn create_drop_path(center: Point, radius: f64) -> BezPath {
    let mut path = BezPath::new();

    // Sharp top point.
    let top_point = center + Vec2::new(0.0, -radius * 0.7);

    // Side points where the semicircle begins, widened for a smooth transition.
    let left_point = center + Vec2::new(-radius * 0.44, 0.0);
    let right_point = center + Vec2::new(radius * 0.44, 0.0);

    // Bottom point of the semicircle.
    let bottom_point = center + Vec2::new(0.0, radius * 0.5);

    // Control points for the top, tapering smoothly to the tip.
    let left_control_top = center + Vec2::new(-radius * 0.35, -radius * 0.25);
    let right_control_top = center + Vec2::new(radius * 0.35, -radius * 0.25);

    // Control points for the lower semicircle.
    // Keep them inside the side points (0.44) to avoid a visible step.
    let left_control_bottom = center + Vec2::new(-radius * 0.44, radius * 0.02);
    let right_control_bottom = center + Vec2::new(radius * 0.44, radius * 0.02);

    // Align these control points with the bottom point to avoid a visible step.
    let bottom_y = radius * 0.5; // Same Y coordinate as `bottom_point`.
    let bottom_left_control = center + Vec2::new(-radius * 0.4, bottom_y);
    let bottom_right_control = center + Vec2::new(radius * 0.4, bottom_y);

    // Start at the sharp top point.
    path.move_to(top_point);

    // Curve to the left point along the left side of the tip.
    path.curve_to(left_control_top, left_point, left_point);

    // Draw the left half of the semicircle; the transition to `bottom_point`
    // is now smooth.
    path.curve_to(left_control_bottom, bottom_left_control, bottom_point);

    // Draw the right half of the semicircle, leaving `bottom_point` smoothly.
    path.curve_to(bottom_right_control, right_control_bottom, right_point);

    // Curve from the right point back to the top along the right side of the tip.
    path.curve_to(right_control_top, top_point, top_point);

    path.close_path();
    path
}
