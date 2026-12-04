//! Shape-agnostic finder detection via connected-component nesting.
//!
//! The classic 1:1:3:1:1 run-length scan ([`super::finder`]) is fast but assumes
//! axis-aligned, roughly-square finder patterns. Real-world symbols - third-party
//! stylizers, hand-drawn codes, or any shape our own editor never produces - break
//! that assumption. This detector keys instead on the one property every finder
//! shares regardless of artwork or angle:
//!
//! ```text
//! dark center  ⊂  light ring  ⊂  dark ring        (all concentric)
//! ```
//!
//! We label dark/light connected components, then for each dark "center" check
//! that rays cast outward in four directions cross the *same* enclosing light
//! component and then the *same* outer dark component, with bounding-box sizes in
//! the finder's ≈7:5:3 ratio. Centroids are rotation-invariant, so this reads
//! symbols at any angle; areas are used for the module estimate so a 45° tilt does
//! not inflate it the way a bounding box would. Alignment patterns (ratio ≈5:3:1)
//! are rejected by the size gate.

use super::binarize::BinaryImage;
use super::finder::Finder;

/// A labeled connected region of one color.
struct Component {
    /// `true` if the component is dark.
    dark: bool,
    /// Pixel count.
    area: u32,
    sum_x: u64,
    sum_y: u64,
    min_x: usize,
    min_y: usize,
    max_x: usize,
    max_y: usize,
    /// Whether the component touches the image border.
    touches_border: bool,
}

impl Component {
    fn centroid(&self) -> (f64, f64) {
        (
            self.sum_x as f64 / self.area as f64,
            self.sum_y as f64 / self.area as f64,
        )
    }
    fn width(&self) -> f64 {
        (self.max_x - self.min_x + 1) as f64
    }
    fn height(&self) -> f64 {
        (self.max_y - self.min_y + 1) as f64
    }
}

/// 8-connected component labeling. Returns the label map (one `usize` per pixel)
/// and the per-label [`Component`] stats.
fn label_components(b: &BinaryImage) -> (Vec<usize>, Vec<Component>) {
    let (w, h) = (b.width, b.height);
    let mut labels = vec![usize::MAX; w * h];
    let mut comps: Vec<Component> = Vec::new();
    let mut stack: Vec<(usize, usize)> = Vec::new();

    for sy in 0..h {
        for sx in 0..w {
            if labels[sy * w + sx] != usize::MAX {
                continue;
            }
            let dark = b.get(sx, sy);
            let id = comps.len();
            let mut comp = Component {
                dark,
                area: 0,
                sum_x: 0,
                sum_y: 0,
                min_x: sx,
                min_y: sy,
                max_x: sx,
                max_y: sy,
                touches_border: false,
            };
            stack.clear();
            stack.push((sx, sy));
            labels[sy * w + sx] = id;
            while let Some((x, y)) = stack.pop() {
                comp.area += 1;
                comp.sum_x += x as u64;
                comp.sum_y += y as u64;
                comp.min_x = comp.min_x.min(x);
                comp.min_y = comp.min_y.min(y);
                comp.max_x = comp.max_x.max(x);
                comp.max_y = comp.max_y.max(y);
                if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                    comp.touches_border = true;
                }
                let x0 = x.saturating_sub(1);
                let y0 = y.saturating_sub(1);
                let x1 = (x + 1).min(w - 1);
                let y1 = (y + 1).min(h - 1);
                for ny in y0..=y1 {
                    for nx in x0..=x1 {
                        let idx = ny * w + nx;
                        if labels[idx] == usize::MAX && b.get(nx, ny) == dark {
                            labels[idx] = id;
                            stack.push((nx, ny));
                        }
                    }
                }
            }
            comps.push(comp);
        }
    }
    (labels, comps)
}

/// Walk from `(cx, cy)` in direction `(dx, dy)`, returning the ordered sequence
/// of distinct component labels crossed (consecutive runs collapsed).
fn ray_labels(
    labels: &[usize],
    w: usize,
    h: usize,
    cx: usize,
    cy: usize,
    dx: i64,
    dy: i64,
) -> Vec<usize> {
    let mut seq = Vec::new();
    let mut last = usize::MAX;
    let mut x = cx as i64;
    let mut y = cy as i64;
    while x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
        let l = labels[y as usize * w + x as usize];
        if l != last {
            seq.push(l);
            last = l;
        }
        x += dx;
        y += dy;
    }
    seq
}

/// Find finder patterns by concentric dark-light-dark nesting.
pub(crate) fn find_finders_contour(b: &BinaryImage) -> Vec<Finder> {
    let (w, h) = (b.width, b.height);
    let (labels, comps) = label_components(b);
    let mut out: Vec<Finder> = Vec::new();

    for (lc, center) in comps.iter().enumerate() {
        // Candidate center: a dark blob not running off the edge.
        if !center.dark || center.touches_border {
            continue;
        }
        let (ccx, ccy) = center.centroid();
        let cxr = ccx.round() as usize;
        let cyr = ccy.round() as usize;
        if cxr >= w || cyr >= h || labels[cyr * w + cxr] != lc {
            continue;
        }

        // Cast rays in the four axis directions; each must cross the same light
        // ring then the same dark ring on its way out of the center.
        let dirs = [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)];
        let mut ring_light = usize::MAX;
        let mut ring_dark = usize::MAX;
        let mut nested = true;
        for (i, &(dx, dy)) in dirs.iter().enumerate() {
            let seq = ray_labels(&labels, w, h, cxr, cyr, dx, dy);
            if seq.len() < 3 || seq[0] != lc {
                nested = false;
                break;
            }
            let (l, d) = (seq[1], seq[2]);
            if comps[l].dark || !comps[d].dark {
                nested = false;
                break;
            }
            if i == 0 {
                ring_light = l;
                ring_dark = d;
            } else if l != ring_light || d != ring_dark {
                nested = false;
                break;
            }
        }
        if !nested {
            continue;
        }

        let light = &comps[ring_light];
        let dark = &comps[ring_dark];
        // The enclosing light ring must be a real enclosed annulus.
        if light.touches_border {
            continue;
        }

        // Size gate: outer:center ≈ 7:3, light:center ≈ 5:3. This is what
        // separates finders (7:5:3) from alignment patterns (5:3:1) and noise.
        let cw = center.width();
        let ch = center.height();
        let dw = dark.width();
        let dh = dark.height();
        let lw = light.width();
        let lh = light.height();
        let ratio_ok = |outer: f64, inner: f64, lo: f64, hi: f64| {
            inner > 0.0 && (outer / inner) >= lo && (outer / inner) <= hi
        };
        if !ratio_ok(dw, cw, 1.9, 2.9)
            || !ratio_ok(dh, ch, 1.9, 2.9)
            || !ratio_ok(lw, cw, 1.3, 2.1)
            || !ratio_ok(lh, ch, 1.3, 2.1)
        {
            continue;
        }
        // Center and outer ring should both be roughly square (loose, to admit
        // stylized and hand-drawn shapes).
        if cw / ch > 2.0 || ch / cw > 2.0 || dw / dh > 1.7 || dh / dw > 1.7 {
            continue;
        }
        // Concentricity: the rings share the center's centroid.
        let (lcx, lcy) = light.centroid();
        let (dcx, dcy) = dark.centroid();
        let tol = cw.max(ch) * 0.8;
        if (lcx - ccx).abs() > tol
            || (lcy - ccy).abs() > tol
            || (dcx - ccx).abs() > tol
            || (dcy - ccy).abs() > tol
        {
            continue;
        }

        // Module size from areas (rotation-invariant): the center spans ~3
        // modules (≈9 module²) and the outer dark ring ≈24 module² for a square
        // finder. Averaging the two estimates is robust to moderate stylization.
        let m_center = (center.area as f64 / 9.0).sqrt();
        let m_ring = (dark.area as f64 / 24.0).sqrt();
        let module = (m_center + m_ring) / 2.0;
        if module < 1.0 {
            continue;
        }

        out.push(Finder {
            x: ccx,
            y: ccy,
            module,
            // High count so contour hits rank ahead of run-length noise; the
            // detector tries the strongest candidates first.
            count: 1000,
        });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::binarize::binarize_otsu;
    use crate::detect::synth::render_qr;
    use qrco_core::Ecc;

    #[test]
    fn finds_three_finders_upright() {
        let (img, _) = render_qr("HELLO WORLD", Ecc::Medium, 8, 4, 0, 255);
        let b = binarize_otsu(&img);
        let finders = find_finders_contour(&b);
        assert!(
            finders.len() >= 3,
            "expected >= 3 concentric finders, got {}",
            finders.len()
        );
        // Module estimate should be close to the rendered scale of 8 px.
        for f in &finders {
            assert!(
                (f.module - 8.0).abs() < 2.0,
                "module {} far from 8",
                f.module
            );
        }
    }

    #[test]
    fn rejects_plain_field() {
        // A blank light image has no concentric dark-light-dark structure.
        let (img, _) = render_qr("X", Ecc::Low, 6, 4, 255, 255);
        let b = binarize_otsu(&img);
        assert!(find_finders_contour(&b).is_empty());
    }
}
