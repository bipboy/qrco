//! Alignment pattern center positions.

use crate::spec::types::Version;

/// Ascending list of alignment-pattern center coordinates for `ver`.
///
/// Each value is used on both axes; the cartesian product gives candidate
/// centers (minus the three that collide with finder patterns). Version 1 has
/// no alignment patterns. Mirrors the encoder's
/// `get_alignment_pattern_positions`.
pub fn alignment_positions(ver: Version) -> Vec<usize> {
    let v = ver.value() as i32;
    if v == 1 {
        return Vec::new();
    }

    let numalign = v / 7 + 2;
    let size = ver.size() as i32;
    let step = if v == 32 {
        26
    } else {
        (v * 4 + numalign * 2 + 1) / (numalign * 2 - 2) * 2
    };

    let mut result: Vec<i32> = (0..numalign - 1).map(|i| size - 7 - i * step).collect();
    result.push(6);
    result.reverse();
    result.into_iter().map(|x| x as usize).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_1_has_none() {
        assert!(alignment_positions(Version::new(1)).is_empty());
    }

    #[test]
    fn known_positions() {
        // ISO/IEC 18004 Annex E.
        assert_eq!(alignment_positions(Version::new(2)), vec![6, 18]);
        assert_eq!(alignment_positions(Version::new(7)), vec![6, 22, 38]);
        assert_eq!(
            alignment_positions(Version::new(32)),
            vec![6, 34, 60, 86, 112, 138]
        );
    }
}
