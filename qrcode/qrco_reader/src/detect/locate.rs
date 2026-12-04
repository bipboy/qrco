//! Locate the symbol from finder candidates: identify the three finder
//! corners, estimate the version, find the bottom-right alignment pattern (for
//! v≥2), and build the grid→image perspective transform.

use super::binarize::BinaryImage;
use super::finder::Finder;
use super::perspective::PerspectiveTransform;

/// A located symbol: the transform from module-grid coordinates to image
/// pixels, and the module side length.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Located {
    pub(crate) transform: PerspectiveTransform,
    pub(crate) size: usize,
}

#[derive(Clone, Copy)]
struct Pt {
    x: f64,
    y: f64,
    module: f64,
}

fn dist2(a: &Pt, b: &Pt) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    dx * dx + dy * dy
}

/// Build a located symbol from three finder corners with a given TR/BL
/// assignment. `swap` exchanges the TR and BL roles (used to try both
/// handedness options). Returns one [`Located`] per candidate version, since a
/// stylized finder's module estimate can be off by enough to shift the version
/// by one; trying neighbors costs little and a wrong size simply fails to decode.
fn build(b: &BinaryImage, finders: &[Finder; 3], swap: bool) -> Vec<Located> {
    let pts: Vec<Pt> = finders
        .iter()
        .map(|f| Pt {
            x: f.x,
            y: f.y,
            module: f.module,
        })
        .collect();

    // The top-left finder is opposite the longest side (the hypotenuse joins
    // the top-right and bottom-left finders).
    let d01 = dist2(&pts[0], &pts[1]);
    let d12 = dist2(&pts[1], &pts[2]);
    let d02 = dist2(&pts[0], &pts[2]);
    let (tl, a, c) = if d12 >= d01 && d12 >= d02 {
        (pts[0], pts[1], pts[2])
    } else if d02 >= d01 && d02 >= d12 {
        (pts[1], pts[0], pts[2])
    } else {
        (pts[2], pts[0], pts[1])
    };

    // Orient so that (tl → tr) × (tl → bl) is positive (consistent handedness).
    let cross = (a.x - tl.x) * (c.y - tl.y) - (a.y - tl.y) * (c.x - tl.x);
    let (mut tr, mut bl) = if cross >= 0.0 { (a, c) } else { (c, a) };
    if swap {
        std::mem::swap(&mut tr, &mut bl);
    }

    let module = (tl.module + tr.module + bl.module) / 3.0;
    if module <= 0.0 {
        return Vec::new();
    }

    // Estimate dimension from finder spacing, then try the rounded version and
    // its immediate neighbors.
    let tltr = dist2(&tl, &tr).sqrt();
    let tlbl = dist2(&tl, &bl).sqrt();
    let est = (tltr / module + tlbl / module) / 2.0 + 7.0;
    let v_mid = (((est - 17.0) / 4.0).round()) as i64;

    let mut out = Vec::new();
    let mut seen = Vec::new();
    for v in [v_mid - 1, v_mid, v_mid + 1] {
        if !(1..=40).contains(&v) || seen.contains(&v) {
            continue;
        }
        seen.push(v);
        let size = (4 * v + 17) as usize;
        out.push(Located {
            transform: build_transform(b, &tl, &tr, &bl, v, size, module),
            size,
        });
    }
    out
}

/// Build the grid→image transform for a fixed version/size, refining with the
/// bottom-right alignment pattern when the symbol has one (v ≥ 2).
fn build_transform(
    b: &BinaryImage,
    tl: &Pt,
    tr: &Pt,
    bl: &Pt,
    v: i64,
    size: usize,
    module: f64,
) -> PerspectiveTransform {
    // Grid centers of the finder patterns.
    let g = 3.5;
    let gs = size as f64 - 3.5;

    if v >= 2 {
        // Provisional affine transform from the three finders to predict the
        // alignment pattern's image position.
        let provisional = PerspectiveTransform::quad_to_quad(
            g,
            g,
            gs,
            g,
            gs,
            gs,
            g,
            gs, // grid: TL, TR, BR-corner, BL
            tl.x,
            tl.y,
            tr.x,
            tr.y,
            tr.x + bl.x - tl.x,
            tr.y + bl.y - tl.y,
            bl.x,
            bl.y,
        );
        let align_grid = size as f64 - 6.5;
        let (ex, ey) = provisional.map(align_grid, align_grid);
        match find_alignment(b, ex, ey, module) {
            Some((ax, ay)) => PerspectiveTransform::quad_to_quad(
                g, g, gs, g, align_grid, align_grid, g, gs, tl.x, tl.y, tr.x, tr.y, ax, ay, bl.x,
                bl.y,
            ),
            None => provisional,
        }
    } else {
        PerspectiveTransform::quad_to_quad(
            g,
            g,
            gs,
            g,
            gs,
            gs,
            g,
            gs,
            tl.x,
            tl.y,
            tr.x,
            tr.y,
            tr.x + bl.x - tl.x,
            tr.y + bl.y - tl.y,
            bl.x,
            bl.y,
        )
    }
}

/// Both handedness options for a finder triple, each expanded over candidate
/// versions (the caller tries each until one decodes).
pub(crate) fn candidates(b: &BinaryImage, finders: &[Finder; 3]) -> Vec<Located> {
    let mut out = build(b, finders, false);
    out.extend(build(b, finders, true));
    out
}

/// Search a window around `(ex, ey)` for an alignment pattern center.
///
/// We key on the innermost feature - the dark center module flanked by the
/// light ring (light-dark-light, ≈1 module each) on both axes. Unlike the full
/// 5-run signature, this stays intact when adjacent data modules merge with the
/// outer ring. Among matches in the window we take the one nearest `(ex, ey)`.
fn find_alignment(b: &BinaryImage, ex: f64, ey: f64, module: f64) -> Option<(f64, f64)> {
    let radius = (module * 5.0).ceil() as i64;
    let cx0 = ex.round() as i64;
    let cy0 = ey.round() as i64;
    let y_lo = (cy0 - radius).max(0);
    let y_hi = (cy0 + radius).min(b.height as i64 - 1);
    let x_lo = (cx0 - radius).max(0) as usize;
    let x_hi = (cx0 + radius).min(b.width as i64 - 1) as usize;

    let near = |len: f64| (len - module).abs() < module / 2.0 + 1.0;
    let mut best: Option<(f64, f64, f64)> = None;

    for y in y_lo..=y_hi {
        let yu = y as usize;
        // Run-length encode the row window.
        let mut runs: Vec<(bool, usize, usize)> = Vec::new();
        let mut x = x_lo;
        while x <= x_hi {
            let dark = b.get(x, yu);
            let start = x;
            let mut len = 0;
            while x <= x_hi && b.get(x, yu) == dark {
                x += 1;
                len += 1;
            }
            runs.push((dark, start, len));
        }
        for w in runs.windows(3) {
            let (d0, _, l0) = w[0];
            let (d1, s1, l1) = w[1];
            let (d2, _, l2) = w[2];
            if !d0 && d1 && !d2 && near(l0 as f64) && near(l1 as f64) && near(l2 as f64) {
                let center_x = s1 as f64 + l1 as f64 / 2.0;
                if let Some(center_y) = vertical_ldl(b, center_x.round() as usize, yu, module, near)
                {
                    let d = (center_x - ex).powi(2) + (center_y - ey).powi(2);
                    if best.map_or(true, |(_, _, bd)| d < bd) {
                        best = Some((center_x, center_y, d));
                    }
                }
            }
        }
    }
    best.map(|(x, y, _)| (x, y))
}

/// Vertical light-dark-light check at column `cx` around row `cy`; returns the
/// refined center y if the central dark run and its light flanks match.
fn vertical_ldl(
    b: &BinaryImage,
    cx: usize,
    cy: usize,
    _module: f64,
    near: impl Fn(f64) -> bool,
) -> Option<f64> {
    if cx >= b.width || !b.get(cx, cy) {
        return None;
    }
    // Extent of the central dark run.
    let mut top = cy as i64;
    while top >= 0 && b.get(cx, top as usize) {
        top -= 1;
    }
    let mut bot = cy;
    while bot < b.height && b.get(cx, bot) {
        bot += 1;
    }
    let dark_len = (bot as i64 - top - 1) as f64;
    // Light flanks.
    let mut up = top;
    let mut lu = 0u32;
    while up >= 0 && !b.get(cx, up as usize) {
        up -= 1;
        lu += 1;
    }
    let mut down = bot;
    let mut ld = 0u32;
    while down < b.height && !b.get(cx, down) {
        down += 1;
        ld += 1;
    }
    if near(dark_len) && near(lu as f64) && near(ld as f64) {
        Some((top as f64 + bot as f64) / 2.0)
    } else {
        None
    }
}
