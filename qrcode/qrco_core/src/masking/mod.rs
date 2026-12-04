use crate::{
    constants::{PENALTY_N1, PENALTY_N2, PENALTY_N3, PENALTY_N4},
    core::qr_code::QrCode,
    helpers::FinderPenalty,
    utils::Mask,
};

// XORs the codeword modules in this QR Code with the given mask pattern.
// The function modules must be marked and the codeword bits must be drawn
// before masking. Due to the arithmetic of XOR, calling apply_mask() with
// the same mask value a second time will undo the mask. A final well-formed
// QR Code needs exactly one (not zero, two, etc.) mask applied.
pub(crate) fn apply_mask(qr: &mut QrCode, mask: Mask) {
    for y in 0..qr.size {
        for x in 0..qr.size {
            let invert: bool = match mask.value() {
                0 => (x + y) % 2 == 0,
                1 => y % 2 == 0,
                2 => x % 3 == 0,
                3 => (x + y) % 3 == 0,
                4 => (x / 3 + y / 2) % 2 == 0,
                5 => x * y % 2 + x * y % 3 == 0,
                6 => (x * y % 2 + x * y % 3) % 2 == 0,
                7 => ((x + y) % 2 + x * y % 3) % 2 == 0,
                _ => unreachable!(),
            };

            *qr.module_mut(x, y).unwrap() ^= invert & !qr.isfunction[(y * qr.size + x) as usize];
        }
    }
}

// Calculates penalty score of the QR Code's modules.
pub(crate) fn get_penalty_score(qr: &QrCode) -> i32 {
    let mut result: i32 = 0;
    let size: i32 = qr.size;

    // Check rows for penalty conditions
    for y in 0..size {
        let mut runcolor = false;
        let mut runx: i32 = 0;
        let mut runhistory = FinderPenalty::new(size);
        for x in 0..size {
            match (qr.module(x, y), runcolor) {
                (true, true) | (false, false) => {
                    runx += 1;
                    match runx {
                        5 => result += PENALTY_N1,
                        _ if runx > 5 => result += 1,
                        _ => {}
                    }
                }
                _ => {
                    runhistory.add_history(runx);
                    if !runcolor {
                        result += runhistory.count_patterns() * PENALTY_N3;
                    }
                    runcolor = !runcolor;
                    runx = 1;
                }
            }
        }
        result += runhistory.terminate_and_count(runcolor, runx) * PENALTY_N3;
    }

    // Check columns for penalty conditions
    for x in 0..size {
        let mut runcolor = false;
        let mut runy: i32 = 0;
        let mut runhistory = FinderPenalty::new(size);
        for y in 0..size {
            match (qr.module(x, y), runcolor) {
                (true, true) | (false, false) => {
                    runy += 1;
                    match runy {
                        5 => result += PENALTY_N1,
                        _ if runy > 5 => result += 1,
                        _ => {}
                    }
                }
                _ => {
                    runhistory.add_history(runy);
                    if !runcolor {
                        result += runhistory.count_patterns() * PENALTY_N3;
                    }
                    runcolor = !runcolor;
                    runy = 1;
                }
            }
        }
        result += runhistory.terminate_and_count(runcolor, runy) * PENALTY_N3;
    }

    // Check for 2x2 blocks with same color
    for y in 0..size - 1 {
        for x in 0..size - 1 {
            let color: bool = qr.module(x, y);
            if [
                qr.module(x + 1, y),
                qr.module(x, y + 1),
                qr.module(x + 1, y + 1),
            ]
            .iter()
            .all(|&c| c == color)
            {
                result += PENALTY_N2;
            }
        }
    }

    // Check module color balance
    let dark: i32 = qr.modules.iter().copied().map(i32::from).sum();
    let total: i32 = size * size;
    let k: i32 = ((dark * 20 - total * 10).abs() + total - 1) / total - 1;
    debug_assert!(0 <= k && k <= 9);
    result += k * PENALTY_N4;
    debug_assert!(0 <= result && result <= 2568888);
    result
}
