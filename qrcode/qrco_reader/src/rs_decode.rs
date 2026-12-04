//! Reed-Solomon errors-and-erasures correction over GF(256).
//!
//! The encoder's generator polynomial has consecutive roots `α^0 … α^(n-1)`
//! (see `qrco_core`'s `reed_solomon_compute_divisor`), i.e. first consecutive
//! root `fcr = 0`. Syndromes are evaluated at the same roots.
//!
//! This is a full errata decoder: given `e` unknown errors and `v` known-position
//! erasures (low-confidence modules flagged by the detector - see
//! [`crate::detect`]), it corrects whenever `2·e + v ≤ ec_len`. With no erasures
//! it degenerates to the classic errors-only bound `2·e ≤ ec_len`, so passing
//! erasure hints can only ever help.
//!
//! Pipeline: syndromes → Forney syndromes (fold in the erasure locator) →
//! Berlekamp-Massey (error locator) → Chien search (positions) → build the full
//! errata locator → Forney (magnitudes) → correct → verify.
//!
//! Polynomials are big-endian (index 0 = highest-degree coefficient), matching
//! the QR codeword layout where `block[0]` is the first codeword.

use qrco_core::spec::gf256::{div, exp, inv, mul};

/// Reasons RS correction can fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RsError {
    /// More errors/erasures than the code can correct for this block.
    TooManyErrors,
}

/// Correct `block` (data + EC codewords, big-endian) in place, given `ec_len`
/// EC symbols. `erasures` lists big-endian positions the detector sampled with
/// low confidence; they are corrected as known-position erasures. Returns the
/// number of corrected symbols (errors + erasures actually applied).
pub(crate) fn rs_correct(
    block: &mut [u8],
    ec_len: usize,
    erasures: &[usize],
) -> Result<usize, RsError> {
    let n = block.len();
    debug_assert!(
        erasures.iter().all(|&p| p < n),
        "erasure position out of block range"
    );
    if erasures.len() > ec_len {
        return Err(RsError::TooManyErrors);
    }

    // Syndromes, stored as [0, S_0, S_1, …, S_{ec_len-1}] (the leading zero keeps
    // the indexing aligned with the Forney/evaluator steps below).
    let synd = syndromes(block, ec_len);
    if synd.iter().all(|&s| s == 0) {
        // A valid codeword: nothing to do, even if erasures were flagged (those
        // modules happened to be read correctly).
        return Ok(0);
    }

    // Fold the erasure locator into the syndromes, then locate the unknown
    // errors among what remains.
    let fsynd = forney_syndromes(&synd, erasures, n);
    let err_loc = error_locator(&fsynd, ec_len, erasures.len());
    let err_loc_rev: Vec<u8> = err_loc.iter().rev().copied().collect();
    let err_pos = match find_errors(&err_loc_rev, n) {
        Some(p) => p,
        None => return Err(RsError::TooManyErrors),
    };

    // Capacity: 2·errors + erasures must fit the EC budget.
    if 2 * err_pos.len() + erasures.len() > ec_len {
        return Err(RsError::TooManyErrors);
    }

    // All errata positions (erasures first), then solve magnitudes.
    let mut all_pos = erasures.to_vec();
    all_pos.extend_from_slice(&err_pos);
    correct_errata(block, &synd, &all_pos)?;

    // Verify the corrected word is now a valid codeword.
    if syndromes(block, ec_len).iter().any(|&s| s != 0) {
        return Err(RsError::TooManyErrors);
    }
    Ok(all_pos.len())
}

/// `[0, S_0, …, S_{ec_len-1}]` where `S_k = R(α^k)` (fcr = 0).
fn syndromes(block: &[u8], ec_len: usize) -> Vec<u8> {
    let mut synd = vec![0u8; ec_len + 1];
    for k in 0..ec_len {
        synd[k + 1] = poly_eval(block, exp(k));
    }
    synd
}

/// Fold the erasure locator into the syndromes (Forney syndromes), so that
/// Berlekamp-Massey on the result yields only the *unknown* error locator.
fn forney_syndromes(synd: &[u8], erasures: &[usize], n: usize) -> Vec<u8> {
    // Erasure powers: position `p` (big-endian) corresponds to locator X = α^(n-1-p).
    let mut fsynd: Vec<u8> = synd[1..].to_vec();
    for &p in erasures {
        let x = exp(n - 1 - p);
        for j in 0..fsynd.len() - 1 {
            fsynd[j] = mul(fsynd[j], x) ^ fsynd[j + 1];
        }
    }
    fsynd
}

/// Berlekamp-Massey over the Forney syndromes. `erase_count` shortens the
/// iteration to the `ec_len − v` syndromes that carry error information.
fn error_locator(synd: &[u8], ec_len: usize, erase_count: usize) -> Vec<u8> {
    let mut err_loc = vec![1u8];
    let mut old_loc = vec![1u8];
    let synd_shift = synd.len().saturating_sub(ec_len);

    for i in 0..(ec_len - erase_count) {
        let k = i + synd_shift;
        let mut delta = synd[k];
        for j in 1..err_loc.len() {
            delta ^= mul(err_loc[err_loc.len() - 1 - j], synd[k - j]);
        }
        old_loc.push(0); // multiply old_loc by x
        if delta != 0 {
            if old_loc.len() > err_loc.len() {
                let new_loc = poly_scale(&old_loc, delta);
                old_loc = poly_scale(&err_loc, inv(delta));
                err_loc = new_loc;
            }
            err_loc = poly_add(&err_loc, &poly_scale(&old_loc, delta));
        }
    }

    // Strip leading zeros.
    while err_loc.len() > 1 && err_loc[0] == 0 {
        err_loc.remove(0);
    }
    err_loc
}

/// Chien search: roots of the (reversed) locator give error positions. Returns
/// `None` if the number of roots disagrees with the locator degree (an
/// uncorrectable pattern).
fn find_errors(err_loc_rev: &[u8], n: usize) -> Option<Vec<usize>> {
    let errs = err_loc_rev.len() - 1;
    let mut positions = Vec::with_capacity(errs);
    for i in 0..n {
        if poly_eval(err_loc_rev, exp(i)) == 0 {
            positions.push(n - 1 - i);
        }
    }
    if positions.len() != errs {
        None
    } else {
        Some(positions)
    }
}

/// Solve and apply the errata magnitudes at the given big-endian positions.
fn correct_errata(block: &mut [u8], synd: &[u8], positions: &[usize]) -> Result<(), RsError> {
    let n = block.len();
    // Locator powers X_j = α^(n-1-p).
    let coef_pos: Vec<usize> = positions.iter().map(|&p| n - 1 - p).collect();
    let errata_loc = errata_locator(&coef_pos);

    // Error evaluator Ω = (rev(synd) · errata_loc), keep the low-order tail.
    let synd_rev: Vec<u8> = synd.iter().rev().copied().collect();
    let prod = poly_mul(&synd_rev, &errata_loc);
    let take = errata_loc.len();
    let omega = &prod[prod.len() - take..];

    let xs: Vec<u8> = coef_pos.iter().map(|&cp| exp(cp)).collect();
    let mut e = vec![0u8; n];
    for (i, &xi) in xs.iter().enumerate() {
        let xi_inv = inv(xi);
        // Λ'(X_i^-1) via the product form (avoids a formal derivative).
        let mut denom = 1u8;
        for (j, &xj) in xs.iter().enumerate() {
            if j != i {
                denom = mul(denom, 1 ^ mul(xi_inv, xj));
            }
        }
        if denom == 0 {
            return Err(RsError::TooManyErrors);
        }
        let y = mul(xi, poly_eval(omega, xi_inv)); // fcr = 0 ⇒ X_i^(1-fcr) = X_i
        e[positions[i]] = div(y, denom);
    }

    for i in 0..n {
        block[i] ^= e[i];
    }
    Ok(())
}

/// Errata locator `∏ (1 + α^{cp} · x)`, big-endian.
fn errata_locator(coef_pos: &[usize]) -> Vec<u8> {
    let mut loc = vec![1u8];
    for &cp in coef_pos {
        loc = poly_mul(&loc, &[exp(cp), 1]);
    }
    loc
}

/// Big-endian polynomial multiply (convolution).
fn poly_mul(p: &[u8], q: &[u8]) -> Vec<u8> {
    let mut r = vec![0u8; p.len() + q.len() - 1];
    for (j, &qj) in q.iter().enumerate() {
        if qj == 0 {
            continue;
        }
        for (i, &pi) in p.iter().enumerate() {
            r[i + j] ^= mul(pi, qj);
        }
    }
    r
}

/// Big-endian polynomial add (XOR), right-aligned on the constant term.
fn poly_add(p: &[u8], q: &[u8]) -> Vec<u8> {
    let len = p.len().max(q.len());
    let mut r = vec![0u8; len];
    for (i, &pi) in p.iter().enumerate() {
        r[i + len - p.len()] = pi;
    }
    for (i, &qi) in q.iter().enumerate() {
        r[i + len - q.len()] ^= qi;
    }
    r
}

/// Scale every coefficient by `x`.
fn poly_scale(p: &[u8], x: u8) -> Vec<u8> {
    p.iter().map(|&c| mul(c, x)).collect()
}

/// Evaluate a big-endian polynomial (index 0 = highest degree) via Horner.
fn poly_eval(coeffs: &[u8], x: u8) -> u8 {
    let mut acc = 0u8;
    for &c in coeffs {
        acc = mul(acc, x) ^ c;
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a valid codeword: data + RS parity, generator roots α^0..α^(n-1).
    fn encode(data: &[u8], ec_len: usize) -> Vec<u8> {
        // Generator g(x) = ∏ (x - α^i), big-endian.
        let mut g = vec![1u8];
        for i in 0..ec_len {
            let root = exp(i);
            let mut ng = vec![0u8; g.len() + 1];
            for (k, &gk) in g.iter().enumerate() {
                ng[k] ^= gk; // gk * x
                ng[k + 1] ^= mul(gk, root); // gk * root
            }
            g = ng;
        }
        let mut msg = data.to_vec();
        msg.extend(std::iter::repeat(0).take(ec_len));
        for i in 0..data.len() {
            let coef = msg[i];
            if coef != 0 {
                for j in 1..g.len() {
                    msg[i + j] ^= mul(g[j], coef);
                }
            }
        }
        let mut out = data.to_vec();
        out.extend_from_slice(&msg[data.len()..]);
        out
    }

    #[test]
    fn clean_codeword_has_zero_syndromes() {
        let code = encode(&[0x10, 0x20, 0x0C, 0x56, 0x61, 0x80], 10);
        for k in 0..10 {
            assert_eq!(poly_eval(&code, exp(k)), 0);
        }
    }

    #[test]
    fn corrects_within_capacity() {
        let ec = 10; // corrects up to 5 errors
        let mut code = encode(&[1, 2, 3, 4, 5, 6, 7, 8, 9], ec);
        let original = code.clone();
        code[0] ^= 0xAB;
        code[3] ^= 0x01;
        code[7] ^= 0xFF;
        code[10] ^= 0x40;
        code[12] ^= 0x99;
        let corrected = rs_correct(&mut code, ec, &[]).unwrap();
        assert_eq!(corrected, 5);
        assert_eq!(code, original);
    }

    #[test]
    fn corrects_single_error() {
        let ec = 4;
        let mut code = encode(&[11, 22, 33, 44, 55], ec);
        let original = code.clone();
        code[2] ^= 0x7E;
        assert_eq!(rs_correct(&mut code, ec, &[]), Ok(1));
        assert_eq!(code, original);
    }

    #[test]
    fn rejects_beyond_capacity() {
        let ec = 6; // corrects up to 3 errors
        let mut code = encode(&[9, 8, 7, 6, 5, 4, 3], ec);
        for i in 0..4 {
            code[i] ^= 0x5A;
        }
        assert_eq!(rs_correct(&mut code, ec, &[]), Err(RsError::TooManyErrors));
    }

    #[test]
    fn no_error_returns_zero() {
        let ec = 8;
        let mut code = encode(&[42, 43, 44, 45], ec);
        assert_eq!(rs_correct(&mut code, ec, &[]), Ok(0));
    }

    #[test]
    fn erasure_positions_do_not_weaken_correction() {
        // Hinting the actual error positions as erasures still corrects them.
        let ec = 8; // corrects up to 4 errors
        let mut code = encode(&[3, 1, 4, 1, 5, 9, 2, 6], ec);
        let original = code.clone();
        code[1] ^= 0x33;
        code[9] ^= 0x80;
        let corrected = rs_correct(&mut code, ec, &[1, 9]).unwrap();
        assert_eq!(corrected, 2);
        assert_eq!(code, original);
    }

    #[test]
    fn erasures_double_the_reach() {
        // 6 corrupted symbols with ec = 8: errors-only fails (6 > 4), but with
        // all six positions known as erasures it succeeds (2·0 + 6 ≤ 8).
        let ec = 8;
        let data = [10u8, 20, 30, 40, 50, 60, 70, 80, 90, 100];
        let mut code = encode(&data, ec);
        let original = code.clone();
        let positions = [0usize, 2, 4, 6, 8, 10];
        for &p in &positions {
            code[p] ^= 0x5A;
        }
        // Errors-only cannot do it.
        let mut errors_only = code.clone();
        assert_eq!(
            rs_correct(&mut errors_only, ec, &[]),
            Err(RsError::TooManyErrors)
        );
        // With erasure positions, it recovers.
        let corrected = rs_correct(&mut code, ec, &positions).unwrap();
        assert_eq!(corrected, 6);
        assert_eq!(code, original);
    }

    #[test]
    fn mixed_errors_and_erasures() {
        // 5 erasures + 1 unknown error, ec = 8: 2·1 + 5 = 7 ≤ 8 ⇒ correctable.
        let ec = 8;
        let data = [1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let mut code = encode(&data, ec);
        let original = code.clone();
        let erasures = [1usize, 3, 5, 7, 9];
        for &p in &erasures {
            code[p] ^= 0x2B;
        }
        code[14] ^= 0xC4; // unknown error, not hinted
        let corrected = rs_correct(&mut code, ec, &erasures).unwrap();
        assert_eq!(corrected, 6);
        assert_eq!(code, original);
    }
}
