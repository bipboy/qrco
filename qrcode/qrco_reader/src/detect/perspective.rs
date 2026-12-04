//! 3×3 projective transform for mapping grid (module) coordinates to image
//! pixels. Closed-form construction from four point correspondences, following
//! the classic square↔quadrilateral decomposition.

/// A 2D projective transform.
///
/// Coefficients are laid out so that for a point `(x, y)`:
/// ```text
/// denom = a13·x + a23·y + a33
/// X = (a11·x + a21·y + a31) / denom
/// Y = (a12·x + a22·y + a32) / denom
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct PerspectiveTransform {
    a11: f64,
    a12: f64,
    a13: f64,
    a21: f64,
    a22: f64,
    a23: f64,
    a31: f64,
    a32: f64,
    a33: f64,
}

impl PerspectiveTransform {
    /// Map grid point `(x, y)` to image coordinates.
    pub(crate) fn map(&self, x: f64, y: f64) -> (f64, f64) {
        let denom = self.a13 * x + self.a23 * y + self.a33;
        let xp = (self.a11 * x + self.a21 * y + self.a31) / denom;
        let yp = (self.a12 * x + self.a22 * y + self.a32) / denom;
        (xp, yp)
    }

    /// Transform mapping the unit square corners to the given quadrilateral
    /// `(0,0)->p0, (1,0)->p1, (1,1)->p2, (0,1)->p3`.
    fn square_to_quad(
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        x3: f64,
        y3: f64,
    ) -> Self {
        let dx3 = x0 - x1 + x2 - x3;
        let dy3 = y0 - y1 + y2 - y3;
        if dx3 == 0.0 && dy3 == 0.0 {
            // Affine.
            PerspectiveTransform {
                a11: x1 - x0,
                a12: y1 - y0,
                a13: 0.0,
                a21: x2 - x1,
                a22: y2 - y1,
                a23: 0.0,
                a31: x0,
                a32: y0,
                a33: 1.0,
            }
        } else {
            let dx1 = x1 - x2;
            let dx2 = x3 - x2;
            let dy1 = y1 - y2;
            let dy2 = y3 - y2;
            let denom = dx1 * dy2 - dx2 * dy1;
            let a13 = (dx3 * dy2 - dx2 * dy3) / denom;
            let a23 = (dx1 * dy3 - dx3 * dy1) / denom;
            PerspectiveTransform {
                a11: x1 - x0 + a13 * x1,
                a12: y1 - y0 + a13 * y1,
                a13,
                a21: x3 - x0 + a23 * x3,
                a22: y3 - y0 + a23 * y3,
                a23,
                a31: x0,
                a32: y0,
                a33: 1.0,
            }
        }
    }

    /// Adjugate (inverse up to scale) - used to invert a square→quad map.
    fn adjoint(&self) -> Self {
        PerspectiveTransform {
            a11: self.a22 * self.a33 - self.a23 * self.a32,
            a12: self.a13 * self.a32 - self.a12 * self.a33,
            a13: self.a12 * self.a23 - self.a13 * self.a22,
            a21: self.a23 * self.a31 - self.a21 * self.a33,
            a22: self.a11 * self.a33 - self.a13 * self.a31,
            a23: self.a13 * self.a21 - self.a11 * self.a23,
            a31: self.a21 * self.a32 - self.a22 * self.a31,
            a32: self.a12 * self.a31 - self.a11 * self.a32,
            a33: self.a11 * self.a22 - self.a12 * self.a21,
        }
    }

    /// Matrix product `self · other`.
    fn times(&self, o: &Self) -> Self {
        PerspectiveTransform {
            a11: self.a11 * o.a11 + self.a21 * o.a12 + self.a31 * o.a13,
            a12: self.a12 * o.a11 + self.a22 * o.a12 + self.a32 * o.a13,
            a13: self.a13 * o.a11 + self.a23 * o.a12 + self.a33 * o.a13,
            a21: self.a11 * o.a21 + self.a21 * o.a22 + self.a31 * o.a23,
            a22: self.a12 * o.a21 + self.a22 * o.a22 + self.a32 * o.a23,
            a23: self.a13 * o.a21 + self.a23 * o.a22 + self.a33 * o.a23,
            a31: self.a11 * o.a31 + self.a21 * o.a32 + self.a31 * o.a33,
            a32: self.a12 * o.a31 + self.a22 * o.a32 + self.a32 * o.a33,
            a33: self.a13 * o.a31 + self.a23 * o.a32 + self.a33 * o.a33,
        }
    }

    /// Build a transform mapping one quadrilateral (grid space) to another
    /// (image space). Points are in order `p0, p1, p2, p3`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn quad_to_quad(
        gx0: f64,
        gy0: f64,
        gx1: f64,
        gy1: f64,
        gx2: f64,
        gy2: f64,
        gx3: f64,
        gy3: f64,
        ix0: f64,
        iy0: f64,
        ix1: f64,
        iy1: f64,
        ix2: f64,
        iy2: f64,
        ix3: f64,
        iy3: f64,
    ) -> Self {
        let grid_to_square = Self::square_to_quad(gx0, gy0, gx1, gy1, gx2, gy2, gx3, gy3).adjoint();
        let square_to_image = Self::square_to_quad(ix0, iy0, ix1, iy1, ix2, iy2, ix3, iy3);
        square_to_image.times(&grid_to_square)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn affine_scale_and_translate() {
        // Grid unit square → image square offset (10,20) scaled ×5.
        let t = PerspectiveTransform::quad_to_quad(
            0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, // grid
            10.0, 20.0, 15.0, 20.0, 15.0, 25.0, 10.0, 25.0, // image
        );
        let (x, y) = t.map(0.5, 0.5);
        assert!((x - 12.5).abs() < 1e-6, "x={x}");
        assert!((y - 22.5).abs() < 1e-6, "y={y}");
    }

    #[test]
    fn projective_corners_round_trip() {
        // A non-affine quad; corners must map exactly.
        let (ix0, iy0, ix1, iy1, ix2, iy2, ix3, iy3) =
            (5.0, 7.0, 100.0, 12.0, 95.0, 90.0, 8.0, 80.0);
        let t = PerspectiveTransform::quad_to_quad(
            0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 0.0, 10.0, ix0, iy0, ix1, iy1, ix2, iy2, ix3, iy3,
        );
        let check = |gx, gy, ex: f64, ey: f64| {
            let (x, y) = t.map(gx, gy);
            assert!(
                (x - ex).abs() < 1e-6 && (y - ey).abs() < 1e-6,
                "({x},{y}) vs ({ex},{ey})"
            );
        };
        check(0.0, 0.0, ix0, iy0);
        check(10.0, 0.0, ix1, iy1);
        check(10.0, 10.0, ix2, iy2);
        check(0.0, 10.0, ix3, iy3);
    }
}
