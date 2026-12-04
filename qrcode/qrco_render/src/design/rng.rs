//! Tiny deterministic PRNG (xoshiro256++) seeded from a single `u64`.
//!
//! We deliberately avoid the `rand` crate (and its `getrandom` wasm shims):
//! the seed is supplied by the caller (the browser passes a value derived from
//! `crypto.getRandomValues`), keeping the generator fully reproducible. The
//! same seed always yields the same design, which lets the UI offer
//! "regenerate this design" later.

/// xoshiro256++ generator with a 256-bit state.
pub(crate) struct Rng {
    state: [u64; 4],
}

impl Rng {
    /// Seed the generator from a single 64-bit value.
    ///
    /// The state is expanded with SplitMix64 so that even low-entropy seeds
    /// (e.g. small integers) produce well-distributed output.
    pub(crate) fn seed(seed: u64) -> Self {
        let mut z = seed;
        let mut next = || {
            z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut x = z;
            x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            x ^ (x >> 31)
        };
        Rng {
            state: [next(), next(), next(), next()],
        }
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        let s = &mut self.state;
        let result = s[0].wrapping_add(s[3]).rotate_left(23).wrapping_add(s[0]);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }

    /// Uniform `f64` in `[0, 1)`.
    #[inline]
    pub(crate) fn unit(&mut self) -> f64 {
        // Use the top 53 bits for a uniform double in [0, 1).
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform `f32` in `[min, max)`.
    #[inline]
    pub(crate) fn range(&mut self, min: f32, max: f32) -> f32 {
        min + self.unit() as f32 * (max - min)
    }

    /// Uniform index in `[0, n)`. Returns 0 for `n == 0`.
    #[inline]
    pub(crate) fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        (self.unit() * n as f64) as usize % n
    }

    /// Returns `true` with probability `p` (clamped to `[0, 1]`).
    #[inline]
    pub(crate) fn chance(&mut self, p: f64) -> bool {
        self.unit() < p.clamp(0.0, 1.0)
    }

    /// Pick a reference to a random element. Panics on empty slices.
    #[inline]
    pub(crate) fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    /// Weighted pick: returns the index chosen proportionally to `weights`.
    /// Falls back to index 0 if all weights are non-positive.
    pub(crate) fn weighted(&mut self, weights: &[f32]) -> usize {
        let total: f32 = weights.iter().copied().filter(|w| *w > 0.0).sum();
        if total <= 0.0 {
            return 0;
        }
        let mut target = self.unit() as f32 * total;
        for (i, &w) in weights.iter().enumerate() {
            if w <= 0.0 {
                continue;
            }
            target -= w;
            if target <= 0.0 {
                return i;
            }
        }
        weights.len().saturating_sub(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_for_same_seed() {
        let mut a = Rng::seed(42);
        let mut b = Rng::seed(42);
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn different_seeds_diverge() {
        let mut a = Rng::seed(1);
        let mut b = Rng::seed(2);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn unit_in_range() {
        let mut r = Rng::seed(7);
        for _ in 0..10_000 {
            let u = r.unit();
            assert!((0.0..1.0).contains(&u));
        }
    }

    #[test]
    fn below_respects_bound() {
        let mut r = Rng::seed(99);
        for _ in 0..10_000 {
            assert!(r.below(5) < 5);
        }
        assert_eq!(r.below(0), 0);
    }

    #[test]
    fn weighted_picks_only_positive() {
        let mut r = Rng::seed(3);
        let weights = [0.0, 5.0, 0.0];
        for _ in 0..1000 {
            assert_eq!(r.weighted(&weights), 1);
        }
    }
}
