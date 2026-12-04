//! GF(2^8) arithmetic with precomputed log/antilog tables.
//!
//! Field generator `α = 2`, primitive polynomial
//! `x^8 + x^4 + x^3 + x^2 + 1` (reduction byte `0x1D`) - the same field the
//! encoder uses for Reed-Solomon. The tables make multiply/inverse O(1), which
//! the decoder's syndrome / Chien / Forney steps rely on.

/// `EXP[i] = α^i` for `i` in `0..255`; the table repeats so indices up to 509
/// are valid without an explicit `% 255` (handy for `log[a] + log[b]`).
/// `EXP[255]` wraps back to `EXP[0] = 1`.
pub static EXP: [u8; 512] = build_exp();

/// `LOG[a]` is the discrete log of `a` (i.e. `α^LOG[a] = a`) for `a != 0`.
/// `LOG[0]` is unused (set to 0).
pub static LOG: [u8; 256] = build_log();

const fn build_exp() -> [u8; 512] {
    let mut exp = [0u8; 512];
    let mut x: u16 = 1;
    let mut i = 0;
    while i < 255 {
        exp[i] = x as u8;
        x <<= 1;
        if x & 0x100 != 0 {
            x ^= 0x11D;
        }
        i += 1;
    }
    // Duplicate the cycle so callers can index with log sums up to 509.
    let mut j = 255;
    while j < 512 {
        exp[j] = exp[j - 255];
        j += 1;
    }
    exp
}

const fn build_log() -> [u8; 256] {
    let mut log = [0u8; 256];
    let mut x: u16 = 1;
    let mut i = 0;
    while i < 255 {
        log[x as usize] = i as u8;
        x <<= 1;
        if x & 0x100 != 0 {
            x ^= 0x11D;
        }
        i += 1;
    }
    log
}

/// Field addition (and subtraction): XOR.
#[inline]
pub const fn add(a: u8, b: u8) -> u8 {
    a ^ b
}

/// Field multiplication.
#[inline]
pub fn mul(a: u8, b: u8) -> u8 {
    if a == 0 || b == 0 {
        0
    } else {
        EXP[LOG[a as usize] as usize + LOG[b as usize] as usize]
    }
}

/// Multiplicative inverse of a non-zero element. `inv(0)` is defined as 0.
#[inline]
pub fn inv(a: u8) -> u8 {
    if a == 0 {
        0
    } else {
        EXP[255 - LOG[a as usize] as usize]
    }
}

/// Field division `a / b`. `div(_, 0)` is defined as 0.
#[inline]
pub fn div(a: u8, b: u8) -> u8 {
    if a == 0 || b == 0 {
        0
    } else {
        EXP[(LOG[a as usize] as usize + 255 - LOG[b as usize] as usize) % 255]
    }
}

/// `α^i` for any `i` (reduced mod 255).
#[inline]
pub fn exp(i: usize) -> u8 {
    EXP[i % 255]
}

/// Evaluate a polynomial (coefficients highest-degree first) at `x` via Horner.
pub fn poly_eval(coeffs: &[u8], x: u8) -> u8 {
    let mut acc = 0u8;
    for &c in coeffs {
        acc = add(mul(acc, x), c);
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_products() {
        assert_eq!(mul(0x53, 0xCA), 0x8f);
        assert_eq!(mul(0, 0x12), 0);
        assert_eq!(mul(1, 1), 1);
        assert_eq!(mul(0xFF, 0xFF), 0xe2);
    }

    #[test]
    fn inverse_is_consistent() {
        for a in 1u16..256 {
            let a = a as u8;
            assert_eq!(mul(a, inv(a)), 1, "inv failed for {a}");
        }
    }

    #[test]
    fn division_matches_mul_inverse() {
        for a in 0u16..256 {
            for b in 1u16..256 {
                let (a, b) = (a as u8, b as u8);
                assert_eq!(div(a, b), mul(a, inv(b)));
            }
        }
    }

    #[test]
    fn exp_log_round_trip() {
        for a in 1u16..256 {
            let a = a as u8;
            assert_eq!(EXP[LOG[a as usize] as usize], a);
        }
    }
}
