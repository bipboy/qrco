//! Sample the module grid through the perspective transform → `BitMatrix`,
//! alongside a per-module confidence map for Reed-Solomon erasure hints.

use crate::bitmatrix::BitMatrix;

use super::binarize::BinaryImage;
use super::image::GrayImage;
use super::locate::Located;

/// Sampled grid: the bit matrix and a per-module confidence in `[0, 1]`
/// (row-major, `size*size`). Confidence is the module-center luma's distance
/// from the dark/light midpoint, normalized by half their separation: a crisp
/// dark or light module scores ≈1, one sitting near the midpoint (ambiguous)
/// scores ≈0 and feeds the decoder as an erasure hint.
pub(crate) struct Sampled {
    pub(crate) matrix: BitMatrix,
    pub(crate) confidence: Vec<f32>,
}

/// Sample each module center via the transform, reading the binary bit and a
/// grayscale-derived confidence. `mid` is the dark/light luma midpoint and
/// `scale` half their separation (clamped ≥1). Returns `None` if the grid maps
/// outside the image.
pub(crate) fn sample(
    b: &BinaryImage,
    gray: &GrayImage,
    mid: f32,
    scale: f32,
    located: &Located,
) -> Option<Sampled> {
    let size = located.size;
    let mut bits = vec![false; size * size];
    let mut confidence = vec![0f32; size * size];
    for row in 0..size {
        for col in 0..size {
            let (px, py) = located.transform.map(col as f64 + 0.5, row as f64 + 0.5);
            let xi = px.round();
            let yi = py.round();
            if xi < 0.0 || yi < 0.0 || xi as usize >= b.width || yi as usize >= b.height {
                return None;
            }
            let (xu, yu) = (xi as usize, yi as usize);
            bits[row * size + col] = b.get(xu, yu);
            let luma = gray.get(xu, yu) as f32;
            confidence[row * size + col] = ((luma - mid).abs() / scale).min(1.0);
        }
    }
    let matrix = BitMatrix::from_bools(size, bits).ok()?;
    Some(Sampled { matrix, confidence })
}
