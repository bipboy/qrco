use std::collections::HashSet;

use vello::kurbo::{BezPath, Point};

use crate::modules::geometry::{GroupContext, GroupModuleGeometry};

/// Corner radius as a fraction of the module - full rounding for the most
/// liquid look.
const RADIUS_FACTOR: f64 = 0.5;

/// "Fluid" connected style. Unlike [`RoundedSquare`], which only rounds the
/// convex outer corners of each module, `Fluid` traces the outline of the whole
/// connected group and rounds **every** corner - convex *and* concave - so the
/// shape flows smoothly, with filleted inner junctions.
///
/// [`RoundedSquare`]: super::rounded_square::RoundedSquare
pub struct Fluid;

/// A directed boundary edge, stored as its start grid-corner together with the
/// unit direction it travels in. Keeping the direction in the key means a
/// corner that has *two* outgoing boundary edges (a checkerboard / saddle
/// junction) is represented unambiguously, instead of one edge clobbering the
/// other in a point-keyed map.
type Edge = ((i32, i32), (i32, i32));

impl GroupModuleGeometry for Fluid {
    fn to_path(&self, ctx: &GroupContext) -> BezPath {
        let cells: HashSet<(i32, i32)> = ctx.group.iter().copied().collect();
        let max_r = ctx.scale * RADIUS_FACTOR;

        // Directed boundary edges, oriented so the filled region is always on
        // the right-hand side of travel (clockwise in screen coordinates).
        let mut edges: HashSet<Edge> = HashSet::new();
        for &(x, y) in &cells {
            if !cells.contains(&(x, y - 1)) {
                edges.insert(((x, y), (1, 0))); // top: L→R
            }
            if !cells.contains(&(x + 1, y)) {
                edges.insert(((x + 1, y), (0, 1))); // right: T→B
            }
            if !cells.contains(&(x, y + 1)) {
                edges.insert(((x + 1, y + 1), (-1, 0))); // bottom: R→L
            }
            if !cells.contains(&(x - 1, y)) {
                edges.insert(((x, y + 1), (0, -1))); // left: B→T
            }
        }

        let mut path = BezPath::new();
        let to_point = |g: (i32, i32)| -> Point {
            Point::new(
                g.0 as f64 * ctx.scale + ctx.border * ctx.scale,
                g.1 as f64 * ctx.scale + ctx.border * ctx.scale,
            )
        };

        // Chain edges into closed loops (outer boundaries + any holes). Starting
        // from an arbitrary unvisited edge is fine: the successor of every edge
        // is fully determined by the local cell occupancy, so each loop is a
        // unique simple cycle regardless of iteration order.
        while let Some(&(start_v, start_d)) = edges.iter().next() {
            let mut loop_pts: Vec<(i32, i32)> = Vec::new();
            let mut v = start_v;
            let mut d = start_d;
            loop {
                loop_pts.push(v);
                edges.remove(&(v, d));
                let nv = (v.0 + d.0, v.1 + d.1);
                let nd = next_dir(nv, d, &cells);
                v = nv;
                d = nd;
                // Closed once the next edge has already been consumed (we are
                // back at the start of this loop).
                if !edges.contains(&(v, d)) {
                    break;
                }
            }

            let simplified = simplify_collinear(&loop_pts);
            if simplified.len() >= 3 {
                let pts: Vec<Point> = simplified.into_iter().map(to_point).collect();
                append_rounded_loop(&mut path, &pts, max_r);
            }
        }

        path
    }
}

/// Rotate a unit direction 90° clockwise (screen coords: +x right, +y down).
fn cw(d: (i32, i32)) -> (i32, i32) {
    (-d.1, d.0)
}

/// Rotate a unit direction 90° counter-clockwise.
fn ccw(d: (i32, i32)) -> (i32, i32) {
    (d.1, -d.0)
}

/// Decide the direction of the boundary edge leaving vertex `v`, given we
/// arrived travelling in direction `d`, keeping the filled region on the right.
///
/// The two cells in front of the vertex (forward-right and forward-left)
/// determine the turn - this is the marching-squares rule, and it resolves
/// saddle/checkerboard junctions deterministically by always turning toward the
/// filled side (diagonally touching modules become separate loops).
fn next_dir(v: (i32, i32), d: (i32, i32), cells: &HashSet<(i32, i32)>) -> (i32, i32) {
    let r = cw(d);
    let l = ccw(d);

    let cell = |off: (i32, i32)| -> (i32, i32) {
        let ox = d.0 + off.0;
        let oy = d.1 + off.1;
        let cx = if ox > 0 { v.0 } else { v.0 - 1 };
        let cy = if oy > 0 { v.1 } else { v.1 - 1 };
        (cx, cy)
    };

    let forward_right = cells.contains(&cell(r));
    let forward_left = cells.contains(&cell(l));

    if !forward_right {
        r // wall turns away → turn right
    } else if forward_left {
        l // filled ahead-left → turn left to keep fill on the right
    } else {
        d // straight
    }
}

/// Drop vertices that lie on a straight run, keeping only true corners.
fn simplify_collinear(pts: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let n = pts.len();
    if n < 3 {
        return pts.to_vec();
    }
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let cur = pts[i];
        let next = pts[(i + 1) % n];
        let d1 = (cur.0 - prev.0, cur.1 - prev.1);
        let d2 = (next.0 - cur.0, next.1 - cur.1);
        // keep only where direction changes (cross product != 0)
        if d1.0 * d2.1 - d1.1 * d2.0 != 0 {
            out.push(cur);
        }
    }
    out
}

/// Append a closed loop with every corner rounded by a quadratic Bézier. The
/// radius is clamped to half the shorter adjacent side, so it rounds convex and
/// concave (reflex) corners uniformly.
fn append_rounded_loop(path: &mut BezPath, pts: &[Point], max_r: f64) {
    let n = pts.len();
    let seg_len = |a: Point, b: Point| ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt();

    // (before, corner, after) for each vertex.
    let mut nodes: Vec<(Point, Point, Point)> = Vec::with_capacity(n);
    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let cur = pts[i];
        let next = pts[(i + 1) % n];
        let len_in = seg_len(prev, cur);
        let len_out = seg_len(cur, next);
        if len_in == 0.0 || len_out == 0.0 {
            nodes.push((cur, cur, cur));
            continue;
        }
        let r = max_r.min(len_in / 2.0).min(len_out / 2.0);
        let din = ((cur.x - prev.x) / len_in, (cur.y - prev.y) / len_in);
        let dout = ((next.x - cur.x) / len_out, (next.y - cur.y) / len_out);
        let before = Point::new(cur.x - din.0 * r, cur.y - din.1 * r);
        let after = Point::new(cur.x + dout.0 * r, cur.y + dout.1 * r);
        nodes.push((before, cur, after));
    }

    path.move_to(nodes[0].2);
    for node in nodes.iter().skip(1) {
        path.line_to(node.0);
        path.quad_to(node.1, node.2);
    }
    path.line_to(nodes[0].0);
    path.quad_to(nodes[0].1, nodes[0].2);
    path.close_path();
}
