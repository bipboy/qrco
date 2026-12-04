const GF256_POLY: u8 = 0x1D;

/// Returns the Reed-Solomon ECC generator polynomial for a given degree.
///
/// ### Arguments
///
/// * `degree` - The degree of the generator polynomial.
///
/// ### Returns
///
/// The generator polynomial.
pub(crate) fn reed_solomon_compute_divisor(degree: usize) -> Vec<u8> {
    assert!((1..=255).contains(&degree), "Degree out of range");
    let mut result = vec![0u8; degree - 1];
    result.push(1); // Start off with the monomial x^0

    let mut root: u8 = 1;
    for _ in 0..degree {
        for j in 0..degree {
            result[j] = reed_solomon_multiply(result[j], root);
            if j + 1 < result.len() {
                result[j] ^= result[j + 1];
            }
        }
        root = reed_solomon_multiply(root, 0x02);
    }
    result
}

/// Calculates the Reed-Solomon error correction codeword using data and divisor polynomials.
///
/// ### Arguments
///
/// * `data` - The data to encode.
/// * `divisor` - The divisor polynomial.
///
/// ### Returns
///
/// The Reed-Solomon error correction codeword.
pub(crate) fn reed_solomon_compute_remainder(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; divisor.len()];
    for &b in data {
        let factor: u8 = b ^ result.remove(0);
        result.push(0);
        for (x, &y) in result.iter_mut().zip(divisor.iter()) {
            *x ^= reed_solomon_multiply(y, factor);
        }
    }
    result
}

/// Multiplies two numbers in GF(2^8) using the Russian peasant multiplication algorithm.
///
/// ### Arguments
///
/// * `x` - The first number to multiply.
/// * `y` - The second number to multiply.
///
/// ### Returns
///
/// The result of the multiplication.
pub(crate) fn reed_solomon_multiply(x: u8, y: u8) -> u8 {
    let mut result: u8 = 0;

    for i in (0..8).rev() {
        result = (result << 1) ^ ((result >> 7) * GF256_POLY);
        if (y >> i) & 1 == 1 {
            result ^= x;
        }
    }

    result
}

#[test]
fn test_reed_solomon_multiply() {
    assert_eq!(reed_solomon_multiply(0, 0), 0);
    assert_eq!(reed_solomon_multiply(1, 0), 0);
    assert_eq!(reed_solomon_multiply(0, 1), 0);
    assert_eq!(reed_solomon_multiply(1, 1), 1);
    assert_eq!(reed_solomon_multiply(0x53, 0xCA), 0x8f);
}

#[test]
fn test_reed_solomon_compute_remainder() {
    let data = [1, 2, 3];
    let divisor = [3, 2, 1];
    let result = reed_solomon_compute_remainder(&data, &divisor);
    assert_eq!(result, [5, 5, 2]);
}

#[test]
fn test_reed_solomon_compute_remainder_empty() {
    let result = reed_solomon_compute_remainder(&[], &[1, 2]);
    assert_eq!(result, [0, 0]);
}

#[test]
#[should_panic]
fn test_reed_solomon_compute_remainder_bad_divisor() {
    reed_solomon_compute_remainder(&[1], &[]);
}

#[test]
fn test_reed_solomon_compute_divisor_generator_degree_5() {
    let expected = [31, 198, 63, 147, 116];
    let result = reed_solomon_compute_divisor(5);
    assert_eq!(result, expected);
}

#[test]
#[should_panic]
fn test_reed_solomon_compute_divisor_out_of_range() {
    reed_solomon_compute_divisor(300);
}

#[test]
fn test_reed_solomon_compute_divisor_degree_1() {
    let expected = [1];
    let result = reed_solomon_compute_divisor(1);
    assert_eq!(result, expected);
}

#[test]
fn test_reed_solomon_compute_divisor_degree_255() {
    let result = reed_solomon_compute_divisor(255);
    assert_eq!(result.len(), 255);
}
