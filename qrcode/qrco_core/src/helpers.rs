const GENERATOR_ELEMENT: u8 = 0x02;
const MAX_DEGREE: usize = 255;

/// Computes a Reed-Solomon ECC generator polynomial for the given degree.
///
/// This function could be implemented as a lookup table over all possible parameter values,
/// instead of as an algorithm.
///
/// # Arguments
///
/// * `degree` - Degree of the polynomial. Must be in the range [1, 255].
///
/// # Returns
///
/// * A fixed-size array of `u8` representing the polynomial coefficients, stored from highest to lowest power,
/// excluding the leading term which is always 1. For example, the polynomial x^3 + 255x^2 + 8x + 93
/// is stored as the uint8 array [255, 8, 93].
///
/// # Errors
///
/// * Returns an error if the degree is out of the valid range.
///
/// # Examples
///
/// ```
/// use crate::qrco::helpers::ecc::compute_divisor;
/// let result = compute_divisor(5).unwrap();
/// ```
pub fn compute_divisor(degree: usize) -> Result<[u8; MAX_DEGREE], &'static str> {
    if !(1..=MAX_DEGREE).contains(&degree) {
        return Err("Invalid degree");
    }

    let mut result = [0u8; MAX_DEGREE];
    result[degree - 1] = 1;

    (0..degree).fold(1, |root, _| {
        update_result(&mut result, degree, root);
        multiply(root, GENERATOR_ELEMENT)
    });

    Ok(result)
}

/// Calculates the remainder of polynomial division in Galois field GF(2^p).
///
/// This implements the Berlekamp-Massey algorithm for Reed-Solomon decoding.
/// The remainder indicates the number of errors in the received data.
///
/// ### Algorithm
///
/// For each coefficient of the data polynomial `data[i]`:
/// 1. Compute the factor: `factor = data[i] * result[0]`
/// 2. For each coef `result[j]` of the result:
///    `result[j] = result[j] + factor * generator[j]`
/// 3. Cyclically shift result left by 1
///
/// This reduces the degree of the result by one on each iteration.
///
pub(crate) fn update_result(result: &mut [u8], degree: usize, root: u8) {
    let new_result = result[..degree]
        .iter()
        .enumerate()
        .map(|(i, &coef)| {
            let mut new_coef = multiply(coef, root);
            if i + 1 < result.len() {
                new_coef ^= result[i + 1];
            }
            new_coef
        })
        .collect::<Vec<_>>();

    result[..degree].copy_from_slice(&new_result);
}

/// Calculates the remainder of polynomial division in a Galois field GF(2^p)
/// using an irreducible generator polynomial.
///
/// This implements the Berlekamp-Massey algorithm for decoding Reed-Solomon codes.
/// The remainder indicates the number of errors in the received data polynomial.
///
/// ### Theory
///
/// Let `g(x)` be the irreducible generator polynomial for GF(2^p).
/// To find the remainder `r(x)` of dividing a data polynomial `d(x)` by `g(x)`,
/// we iteratively reduce the degree of `r(x)` using the division algorithm:
///
/// ```text
/// 1. r(x) := d(x)
/// 2. for each coefficient d_i in d(x):
///    2.1. Compute f(x) := d_i * x^i
///    2.2. Substitute x = r(x)[0] into f(x) to get a factor b
///    2.3. r(x) := r(x) - b * g(x) // Reduce degree of r(x)
/// 3. return r(x)
/// ```
///
/// The resulting remainder r(x) indicates the number of errors.
///
/// ### Arguments
///
/// * `data` - Received data polynomial coefficients
/// * `divisor` - Generator polynomial coefficients
///
/// ### Return
///
/// Remainder polynomial coefficients, indicating the number of errors
pub fn compute_remainder(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; divisor.len() - 1];
    for &b in data {
        let factor = b ^ result[0];
        for (res, &div) in result.iter_mut().zip(&divisor[..divisor.len() - 1]) {
            *res ^= multiply(div, factor);
        }
        result.rotate_left(1);
    }

    result
}

/// Performs multiplication in Galois field GF(2^8) using the primitive
/// polynomial x^8 + x^4 + x^3 + x^2 + 1 (0b100110001 in binary).
///
/// All inputs are valid 8-bit values. Returns the product `x * y` modulo the primitive polynomial.
///
/// ### Examples
///
/// ```
/// let x = 0b01010101;
/// let y = 0b10101010;
///
/// assert_eq!(0b10000010, multiply(x, y));
/// ```
/// Multiplies two bytes in the GF(2^8) field using the polynomial 0b100110001.
pub(crate) fn multiply(x: u8, y: u8) -> u8 {
    (0..8).rev().fold(0, |z, i| {
        let z = gf256_shift(z);
        z ^ mask_if_bit_set(y, i) * x
    })
}

/// Shifts the byte left and XORs with 0x1D if the highest bit is set.
///
/// ### Arguments
///
/// * `z` - The byte to shift.
///
/// ### Returns
///
/// The shifted byte.
fn gf256_shift(z: u8) -> u8 {
    z << 1 ^ ((z >> 7) * 0x1D)
}

/// Masks the byte with the i-th bit of y.
/// If the i-th bit is set, this returns the byte. Otherwise, it returns 0.
///
/// ### Arguments
///
/// * `y` - The byte to mask.
/// * `i` - The bit index to mask.
///
/// ### Returns
///
/// The masked byte.
fn mask_if_bit_set(y: u8, i: usize) -> u8 {
    (y >> i) & 1
}

/// Represents the penalty associated with finder patterns in a QR code.
#[derive(Debug)]
pub(crate) struct FinderPenalty {
    pub qr_size: i32,
    pub run_history: [i32; 7],
}

impl FinderPenalty {
    /// Creates a new `FinderPenalty` with the given QR size.
    ///
    /// ### Arguments
    ///
    /// * `size` - The size of the QR code.
    ///
    /// ### Returns
    ///
    /// A new `FinderPenalty` instance.
    pub(crate) fn new(size: i32) -> Self {
        Self {
            qr_size: size,
            run_history: [0i32; 7],
        }
    }

    /// Pushes the given value to the front of the run history and drops the last value.
    ///
    /// ### Arguments
    ///
    /// * `current_run_length` - The current run length.
    pub(crate) fn add_history(&mut self, mut current_run_length: i32) {
        let run_history = &mut self.run_history;

        if run_history[0] == 0 {
            current_run_length += self.qr_size;
        }

        run_history.rotate_left(1);
        run_history[0] = current_run_length;
    }

    /// Counts the number of patterns in the run history.
    /// Can only be called immediately after a light run is added, and returns either 0, 1, or 2.
    ///
    /// ### Returns
    ///
    /// The number of patterns in the run history.
    pub(crate) fn count_patterns(&self) -> i32 {
        let n = self.run_history[1];

        let core = (n > 0)
            & (self.run_history[2] == n)
            & (self.run_history[3] == n * 3)
            & (self.run_history[4] == n)
            & (self.run_history[5] == n);

        let first = (core & (self.run_history[0] >= n * 4) & (self.run_history[6] >= n)) as u32;
        let second = (core & (self.run_history[6] >= n * 4) & (self.run_history[0] >= n)) as u32;

        (first.count_ones() + second.count_ones()) as i32
    }

    /// Terminates the current run and counts the patterns.
    /// Must be called at the end of a line (row or column) of modules.
    ///
    /// ### Arguments
    ///
    /// * `current_run_color` - The color of the current run.
    /// * `current_run_length` - The length of the current run.
    ///
    /// ### Returns
    ///
    /// The number of patterns in the run history.
    pub(crate) fn terminate_and_count(
        mut self,
        current_run_color: bool,
        mut current_run_length: i32,
    ) -> i32 {
        if current_run_color {
            // Terminate dark run
            self.add_history(current_run_length);
            current_run_length = 0;
        }
        current_run_length += self.qr_size; // Add light border to final run
        self.add_history(current_run_length);
        self.count_patterns()
    }
}

#[test]
fn test_add_history() {
    let mut penalty = FinderPenalty::new(5);
    penalty.add_history(3);
    assert_eq!(penalty.run_history[0], 8);
}

#[test]
fn test_count_patterns() {
    let penalty = FinderPenalty {
        qr_size: 5,
        run_history: [3, 2, 2, 6, 2, 2, 3],
    };
    assert_eq!(penalty.count_patterns(), 0);
}

#[test]
fn test_valid_degree() {
    let result = compute_divisor(5);
    assert!(result.is_ok());
}

#[test]
fn test_invalid_degree() {
    let result = compute_divisor(256);
    assert!(result.is_err());
}

#[test]
fn test_coefficients() {
    let result = compute_divisor(5).unwrap();
    assert_eq!(result[4], 116);
}

#[test]
fn test_multiply() {
    assert_eq!(multiply(0x53, 0xCA), 0x8f);
    assert_eq!(multiply(0x00, 0xCA), 0x00);
    assert_eq!(multiply(0x53, 0x00), 0x00);
    assert_eq!(multiply(0xFF, 0xFF), 0xe2);
}

#[test]
fn test_multiply_commutativity() {
    // Multiplication should be commutative
    for i in 0..255 {
        for j in 0..255 {
            assert_eq!(multiply(i, j), multiply(j, i));
        }
    }
}

#[test]
fn test_compute_remainder() {
    let data = [0x03, 0x77, 0x55, 0x7D];
    let divisor = [0x02, 0x03, 0x04, 0x05];
    let expected = vec![0xc1, 0xb6, 0x46];
    assert_eq!(compute_remainder(&data, &divisor), expected);
}

#[test]
fn test_update_result() {
    let mut result = vec![1, 2, 3, 4, 5];
    update_result(&mut result, 4, 2);
    assert_eq!(result, vec![0, 7, 2, 13, 5]);
}

#[test]
fn test_compute_divisor_valid_degree() {
    let degree = 5;
    let expected_result: [u8; MAX_DEGREE] = [
        31, 198, 63, 147, 116, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];

    match compute_divisor(degree) {
        Ok(result) => assert_eq!(result, expected_result),
        Err(_) => panic!("Failed due to invalid degree, but degree was valid."),
    }
}

#[test]
fn test_compute_divisor_invalid_degree() {
    let invalid_degree = 0;

    match compute_divisor(invalid_degree) {
        Ok(_) => panic!("Should have failed due to invalid degree."),
        Err(e) => assert_eq!(e, "Invalid degree"),
    }
}

#[test]
fn test_terminate_and_count() {
    let penalty = FinderPenalty::new(5);
    let result = penalty.terminate_and_count(true, 3);
    assert_eq!(result, 0);

    let penalty = FinderPenalty::new(5);
    let result = penalty.terminate_and_count(false, 3);
    assert_eq!(result, 0);
}
