//! Function-module map of a QR symbol.
//!
//! Marks every module that is *not* data: finder patterns + separators, timing
//! patterns, alignment patterns, the format-information strips, the version-
//! information blocks (v7+) and the fixed dark module. The decoder needs this
//! to skip function modules while walking the data region - it mirrors the
//! encoder's `draw_function_patterns` exactly.

use crate::spec::alignment::alignment_positions;
use crate::spec::types::Version;

/// A boolean grid marking which modules are function (non-data) modules.
pub struct FunctionMap {
    size: usize,
    marks: Vec<bool>,
}

impl FunctionMap {
    /// Symbol side length in modules.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Whether module `(x, y)` (column, row) is a function module.
    #[inline]
    pub fn is_function(&self, x: usize, y: usize) -> bool {
        self.marks[y * self.size + x]
    }

    #[inline]
    fn mark(&mut self, x: i32, y: i32) {
        if (0..self.size as i32).contains(&x) && (0..self.size as i32).contains(&y) {
            self.marks[y as usize * self.size + x as usize] = true;
        }
    }
}

/// Build the function-module map for `ver`.
pub fn function_map(ver: Version) -> FunctionMap {
    let size = ver.size();
    let mut map = FunctionMap {
        size,
        marks: vec![false; size * size],
    };
    let s = size as i32;

    // Timing patterns (row 6 and column 6).
    for i in 0..s {
        map.mark(6, i);
        map.mark(i, 6);
    }

    // Three finder patterns + separators (9×9 region, clipped to bounds).
    for &(cx, cy) in &[(3, 3), (s - 4, 3), (3, s - 4)] {
        for dy in -4..=4 {
            for dx in -4..=4 {
                map.mark(cx + dx, cy + dy);
            }
        }
    }

    // Alignment patterns (skip the three that overlap finder corners).
    let positions = alignment_positions(ver);
    let n = positions.len();
    for i in 0..n {
        for j in 0..n {
            let finder_corner =
                (i == 0 && j == 0) || (i == 0 && j == n - 1) || (i == n - 1 && j == 0);
            if finder_corner {
                continue;
            }
            let (cx, cy) = (positions[i] as i32, positions[j] as i32);
            for dy in -2..=2 {
                for dx in -2..=2 {
                    map.mark(cx + dx, cy + dy);
                }
            }
        }
    }

    // Format information (two copies). Coordinates mirror `draw_format_bits`.
    for i in 0..6 {
        map.mark(8, i);
    }
    map.mark(8, 7);
    map.mark(8, 8);
    map.mark(7, 8);
    for i in 9..15 {
        map.mark(14 - i, 8);
    }
    for i in 0..8 {
        map.mark(s - 1 - i, 8);
    }
    for i in 8..15 {
        map.mark(8, s - 15 + i);
    }
    map.mark(8, s - 8); // always-dark module

    // Version information (v7+): two 6×3 blocks.
    if ver.value() >= 7 {
        for i in 0..18 {
            let a = s - 11 + i % 3;
            let b = i / 3;
            map.mark(a, b);
            map.mark(b, a);
        }
    }

    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::blocks::num_raw_data_modules;

    #[test]
    fn data_module_count_matches_spec() {
        // Non-function modules must equal the raw data module count for every
        // version - a strong cross-check against `num_raw_data_modules`.
        for v in 1u8..=40 {
            let ver = Version::new(v);
            let map = function_map(ver);
            let total = map.size() * map.size();
            let function = map.marks.iter().filter(|&&f| f).count();
            let data = total - function;
            assert_eq!(data, num_raw_data_modules(ver), "version {v}");
        }
    }

    #[test]
    fn finder_corner_is_function() {
        let map = function_map(Version::new(1));
        assert!(map.is_function(0, 0));
        assert!(map.is_function(6, 6));
        // Center of the data area on v1 is not a function module.
        assert!(!map.is_function(10, 10));
    }
}
