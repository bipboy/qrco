//! Finder pattern detection via the 1:1:3:1:1 dark:light run-length signature.
//!
//! Rows are scanned for the ratio; each hit is confirmed with a vertical
//! cross-check and clustered with nearby hits. The result is a set of candidate
//! finder centers with their estimated module size. A contour-based fallback
//! for heavily stylized finders is layered on top by the detector.

use super::binarize::BinaryImage;

/// A detected finder pattern center (sub-pixel) and its module size estimate.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Finder {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) module: f64,
    pub(crate) count: u32,
}

/// Check the five run lengths against the 1:1:3:1:1 ratio; return the module
/// size if they match.
fn matches_ratio(counts: &[u32; 5]) -> Option<f64> {
    let total: u32 = counts.iter().sum();
    if total < 7 {
        return None;
    }
    let module = total as f64 / 7.0;
    let max_var = module / 2.0;
    let c = |i: usize| counts[i] as f64;
    let ok = (c(0) - module).abs() < max_var
        && (c(1) - module).abs() < max_var
        && (c(2) - 3.0 * module).abs() < 3.0 * max_var
        && (c(3) - module).abs() < max_var
        && (c(4) - module).abs() < max_var;
    if ok { Some(module) } else { None }
}

/// Center coordinate of the middle run given counts ending at `end`.
fn center_from_end(counts: &[u32; 5], end: usize) -> f64 {
    end as f64 - counts[4] as f64 - counts[3] as f64 - counts[2] as f64 / 2.0
}

/// Vertical cross-check at column `cx` around row `cy`; returns refined center
/// y and module size if the vertical profile also matches 1:1:3:1:1.
fn cross_check_vertical(
    b: &BinaryImage,
    cx: usize,
    cy: usize,
    max_count: u32,
) -> Option<(f64, f64)> {
    let h = b.height;
    let mut counts = [0u32; 5];

    // Center run (dark) upward.
    let mut y = cy as i64;
    while y >= 0 && b.get(cx, y as usize) {
        counts[2] += 1;
        y -= 1;
    }
    if y < 0 {
        return None;
    }
    // Light run upward.
    while y >= 0 && !b.get(cx, y as usize) && counts[1] <= max_count {
        counts[1] += 1;
        y -= 1;
    }
    if y < 0 || counts[1] > max_count {
        return None;
    }
    // Dark run upward.
    while y >= 0 && b.get(cx, y as usize) && counts[0] <= max_count {
        counts[0] += 1;
        y -= 1;
    }
    if counts[0] > max_count {
        return None;
    }

    // Center run downward (continue counts[2]).
    let mut y = cy as i64 + 1;
    while (y as usize) < h && b.get(cx, y as usize) {
        counts[2] += 1;
        y += 1;
    }
    if y as usize >= h {
        return None;
    }
    // Light run downward.
    while (y as usize) < h && !b.get(cx, y as usize) && counts[3] <= max_count {
        counts[3] += 1;
        y += 1;
    }
    if y as usize >= h || counts[3] > max_count {
        return None;
    }
    // Dark run downward.
    while (y as usize) < h && b.get(cx, y as usize) && counts[4] <= max_count {
        counts[4] += 1;
        y += 1;
    }
    if counts[4] > max_count {
        return None;
    }

    let module = matches_ratio(&counts)?;
    let center_y = center_from_end(&counts, y as usize);
    Some((center_y, module))
}

/// Find candidate finder patterns in a binary image.
pub(crate) fn find_finders(b: &BinaryImage) -> Vec<Finder> {
    let (w, h) = (b.width, b.height);
    let mut clusters: Vec<Finder> = Vec::new();

    for y in 0..h {
        let mut counts = [0u32; 5];
        let mut current = 0usize;
        for x in 0..w {
            let dark = b.get(x, y);
            if dark == (current % 2 == 0) {
                counts[current] += 1;
            } else if current < 4 {
                current += 1;
                counts[current] += 1;
            } else {
                // Five runs complete; test the ratio.
                if let Some(module) = matches_ratio(&counts) {
                    let cx = center_from_end(&counts, x);
                    let max_count = (counts[2] as f64) as u32 + 2;
                    if let Some((cy, vmodule)) =
                        cross_check_vertical(b, cx.round() as usize, y, max_count.max(counts[2]))
                    {
                        let module = (module + vmodule) / 2.0;
                        merge_candidate(&mut clusters, cx, cy, module);
                    }
                }
                // Shift window: drop first two runs, keep last three.
                counts = [counts[2], counts[3], counts[4], 1, 0];
                current = 3;
            }
        }
        // End-of-row: evaluate a trailing complete pattern.
        if current == 4 {
            if let Some(module) = matches_ratio(&counts) {
                let cx = center_from_end(&counts, w);
                let max_count = counts[2] + 2;
                if let Some((cy, vmodule)) =
                    cross_check_vertical(b, cx.round() as usize, y, max_count)
                {
                    let module = (module + vmodule) / 2.0;
                    merge_candidate(&mut clusters, cx, cy, module);
                }
            }
        }
    }

    clusters.retain(|f| f.count >= 2);
    clusters.sort_by(|a, b| b.count.cmp(&a.count));
    clusters
}

/// Merge a hit into an existing nearby cluster, or push a new one.
fn merge_candidate(clusters: &mut Vec<Finder>, x: f64, y: f64, module: f64) {
    for f in clusters.iter_mut() {
        if (f.x - x).abs() <= f.module && (f.y - y).abs() <= f.module {
            let n = f.count as f64;
            f.x = (f.x * n + x) / (n + 1.0);
            f.y = (f.y * n + y) / (n + 1.0);
            f.module = (f.module * n + module) / (n + 1.0);
            f.count += 1;
            return;
        }
    }
    clusters.push(Finder {
        x,
        y,
        module,
        count: 1,
    });
}
