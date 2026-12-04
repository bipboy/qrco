use crate::utils::*;

mod reed_solomon;

pub(crate) mod qr_code {
    use std::fmt::Display;

    use reed_solomon::{reed_solomon_compute_divisor, reed_solomon_compute_remainder};

    use super::*;

    /// QR code
    ///
    /// Represents an immutable square grid of light and dark modules.
    /// Can encode text or binary data.
    ///
    /// Supports versions 1 to 40, error correction levels L to H,
    /// and 4 modes for encoding character data.
    ///
    /// Ways to create:
    ///
    /// - High level: pass data to encode_text() or encode_binary()
    /// - Mid level: pass segments to encode_segments()
    /// - Low level: pass codeword bytes and version to encode_codewords()
    #[derive(Clone, PartialEq, Eq, Debug)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct QrCode {
        // Version number from 1 to 40
        pub version: Version,

        // Size from 21 to 177 modules
        pub size: i32,

        // Error correction level
        pub errorcorrectionlevel: Ecc,

        // Mask index from 0 to 7
        pub mask: Mask,

        // Grid of modules (false = light)
        pub modules: Vec<bool>,

        // Function module indicators
        pub isfunction: Vec<bool>,
    }

    impl Display for QrCode {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(
                f,
                "(Version: {:?}, Size: {}, Ecl: {:?}, Mask: {:?}, Modules vector length: {:?}, isFunction: {:?})",
                self.version.value(),
                self.size,
                self.errorcorrectionlevel,
                self.mask.value(),
                self.modules.len(),
                self.isfunction
            )
        }
    }

    impl QrCode {
        /// Returns this QR Code's version, in the range [1, 40].
        ///
        /// ### Returns
        ///
        /// The version.
        pub fn version(&self) -> Version {
            self.version
        }

        /// Returns this QR Code's size, in the range [21, 177].
        ///
        /// ### Returns
        ///
        /// The size.
        pub fn size(&self) -> i32 {
            self.size
        }

        /// Returns this QR Code's error correction level.
        pub fn error_correction_level(&self) -> Ecc {
            self.errorcorrectionlevel
        }

        /// Returns this QR Code's mask, in the range [0, 7].
        ///
        /// ### Returns
        ///
        /// The mask.
        pub fn mask(&self) -> Mask {
            self.mask
        }

        /// Returns the color of the module (pixel) at the given coordinates,
        /// which is `false` for light or `true` for dark.
        ///
        /// The top left corner has the coordinates (x=0, y=0). If the given
        /// coordinates are out of bounds, then `false` (light) is returned.
        ///
        /// ### Arguments
        ///
        /// * `x` - The x coordinate.
        /// * `y` - The y coordinate.
        ///
        /// ### Returns
        ///
        /// The color of the module.
        pub fn get_module(&self, x: i32, y: i32) -> bool {
            (0..self.size).contains(&x) && (0..self.size).contains(&y) && self.module(x, y)
        }

        /// Returns the color of the module at the given coordinates, which must be in bounds.
        ///
        /// ### Arguments
        ///
        /// * `x` - The x coordinate.
        /// * `y` - The y coordinate.
        ///
        /// ### Returns
        ///
        /// The color of the module.
        pub(crate) fn module(&self, x: i32, y: i32) -> bool {
            self.modules[(y * self.size + x) as usize]
        }

        /// Returns a mutable reference to the module's color at the given coordinates, which must be in bounds.
        ///
        /// ### Arguments
        ///
        /// * `x` - The x coordinate.
        /// * `y` - The y coordinate.
        ///
        /// ### Returns
        ///
        /// A mutable reference to the module's color.
        pub(crate) fn module_mut(&mut self, x: i32, y: i32) -> Option<&mut bool> {
            if x < 0 || x >= self.size || y < 0 || y >= self.size {
                None
            } else {
                Some(&mut self.modules[(y * self.size + x) as usize])
            }
        }

        /*---- Drawing function modules ----*/

        /// Reads this object's version field, and draws and marks all function modules.
        ///
        /// ### Returns
        ///
        /// None.
        pub(crate) fn draw_function_patterns(&mut self) {
            // Draw horizontal and vertical timing patterns
            let size: i32 = self.size;
            for i in 0..size {
                self.set_function_module(6, i, i % 2 == 0);
                self.set_function_module(i, 6, i % 2 == 0);
            }

            // Draw 3 finder patterns (all corners except bottom right; overwrites some timing modules)
            self.draw_finder_pattern(3, 3);
            self.draw_finder_pattern(size - 4, 3);
            self.draw_finder_pattern(3, size - 4);

            // Draw numerous alignment patterns
            let alignpatpos: Vec<i32> = crate::spec::alignment::alignment_positions(self.version)
                .into_iter()
                .map(|p| p as i32)
                .collect();
            let numalign: usize = alignpatpos.len();
            for i in 0..numalign {
                for j in 0..numalign {
                    // Don't draw on the three finder corners
                    if !(i == 0 && j == 0
                        || i == 0 && j == numalign - 1
                        || i == numalign - 1 && j == 0)
                    {
                        self.draw_alignment_pattern(alignpatpos[i], alignpatpos[j]);
                    }
                }
            }

            // Draw configuration data
            self.draw_format_bits(Mask::new(0)); // Dummy mask value; overwritten later in the constructor
            self.draw_version();
        }

        // Draws two copies of the format bits (with its own error correction code)
        // based on the given mask and this object's error correction level field.
        pub(crate) fn draw_format_bits(&mut self, mask: Mask) {
            // Calculate error correction code and pack bits
            let bits: u32 = {
                // errcorrlvl is uint2, mask is uint3
                let data: u32 =
                    u32::from(self.errorcorrectionlevel.format_bits() << 3 | mask.value());
                let mut rem: u32 = data;
                for _ in 0..10 {
                    rem = (rem << 1) ^ ((rem >> 9) * 0x537);
                }
                (data << 10 | rem) ^ 0x5412 // uint15
            };
            debug_assert_eq!(bits >> 15, 0);

            // Draw first copy
            for i in 0..6 {
                self.set_function_module(8, i, get_bit(bits, i));
            }
            self.set_function_module(8, 7, get_bit(bits, 6));
            self.set_function_module(8, 8, get_bit(bits, 7));
            self.set_function_module(7, 8, get_bit(bits, 8));
            for i in 9..15 {
                self.set_function_module(14 - i, 8, get_bit(bits, i));
            }

            // Draw second copy
            let size: i32 = self.size;
            for i in 0..8 {
                self.set_function_module(size - 1 - i, 8, get_bit(bits, i));
            }
            for i in 8..15 {
                self.set_function_module(8, size - 15 + i, get_bit(bits, i));
            }
            self.set_function_module(8, size - 8, true); // Always dark
        }

        // Draws two copies of the version bits (with its own error correction code),
        // based on this object's version field, iff 7 <= version <= 40.
        fn draw_version(&mut self) {
            if self.version.value() < 7 {
                return;
            }

            // Calculate error correction code and pack bits
            let bits: u32 = {
                let data = u32::from(self.version.value()); // uint6, in the range [7, 40]
                let mut rem: u32 = data;
                for _ in 0..12 {
                    rem = (rem << 1) ^ ((rem >> 11) * 0x1F25);
                }
                data << 12 | rem // uint18
            };
            debug_assert_eq!(bits >> 18, 0);

            // Draw two copies
            for i in 0..18 {
                let bit: bool = get_bit(bits, i);
                let a: i32 = self.size - 11 + i % 3;
                let b: i32 = i / 3;
                self.set_function_module(a, b, bit);
                self.set_function_module(b, a, bit);
            }
        }

        // Draws a 9*9 finder pattern including the border separator,
        // with the center module at (x, y). Modules can be out of bounds.
        fn draw_finder_pattern(&mut self, x: i32, y: i32) {
            for dy in -4..=4 {
                for dx in -4..=4 {
                    let xx: i32 = x + dx;
                    let yy: i32 = y + dy;
                    if (0..self.size).contains(&xx) && (0..self.size).contains(&yy) {
                        let dist: i32 = std::cmp::max(dx.abs(), dy.abs());
                        self.set_function_module(xx, yy, dist != 2 && dist != 4);
                    }
                }
            }
        }

        // Draws a 5*5 alignment pattern, with the center module
        // at (x, y). All modules must be in bounds.
        fn draw_alignment_pattern(&mut self, x: i32, y: i32) {
            for dy in -2..=2 {
                for dx in -2..=2 {
                    self.set_function_module(
                        x + dx,
                        y + dy,
                        std::cmp::max(dx.abs(), dy.abs()) != 1,
                    );
                }
            }
        }

        /// Sets the color of a module and marks it as a function module.
        /// Only used by the constructor. Coordinates must be in bounds.
        fn set_function_module(&mut self, x: i32, y: i32, isdark: bool) {
            *self.module_mut(x, y).unwrap() = isdark;
            self.isfunction[(y * self.size + x) as usize] = true;
        }

        /// Returns byte string with error correction codewords based on version and error correction level.
        pub(crate) fn add_ecc_and_interleave(&self, data: &[u8]) -> Vec<u8> {
            let ver = self.version;
            let ecl = self.errorcorrectionlevel;

            assert_eq!(
                data.len(),
                crate::spec::blocks::num_data_codewords(ver, ecl),
                "Illegal argument"
            );

            // Calculate parameters
            let n_blocks = crate::spec::blocks::num_blocks(ver, ecl);
            let block_ecc_len = crate::spec::blocks::ec_codewords_per_block(ver, ecl);
            let raw_codewords = crate::spec::blocks::total_codewords(ver);
            let n_short_blocks = n_blocks - raw_codewords % n_blocks;
            let short_block_len = raw_codewords / n_blocks;

            // Split data, append ECC
            let mut blocks = Vec::<Vec<u8>>::with_capacity(n_blocks);
            let rs_div = reed_solomon_compute_divisor(block_ecc_len);
            let mut k = 0;
            for i in 0..n_blocks {
                let dat_len = short_block_len - block_ecc_len
                    + match i >= n_short_blocks {
                        true => 1,
                        false => 0,
                    };
                let mut dat = data[k..k + dat_len].to_vec();
                k += dat_len;
                let ecc = reed_solomon_compute_remainder(&dat, &rs_div);
                if i < n_short_blocks {
                    dat.push(0);
                }
                dat.extend_from_slice(&ecc);
                blocks.push(dat);
            }

            // Interleave bytes
            let mut result = Vec::<u8>::with_capacity(raw_codewords);
            for i in 0..=short_block_len {
                for (j, block) in blocks.iter().enumerate() {
                    // Skip the padding byte in short blocks
                    if i != short_block_len - block_ecc_len || j >= n_short_blocks {
                        result.push(block[i]);
                    }
                }
            }
            result
        }

        /// Draws 8-bit codewords onto the QR Code's data area.
        ///
        /// ### Arguments
        ///
        /// * `data` - The 8-bit codewords to draw.
        pub(crate) fn draw_codewords(&mut self, data: &[u8]) {
            assert_eq!(
                data.len(),
                crate::spec::blocks::total_codewords(self.version),
                "Illegal argument"
            );

            // Bit index into the data
            let mut i: usize = 0;

            // Zigzag scan
            let mut right: i32 = self.size - 1;
            while right >= 1 {
                // Adjust for 6th column skip
                right = match right {
                    6 => 5,
                    _ => right,
                };

                for vert in 0..self.size {
                    for j in 0..2 {
                        let x: i32 = right - j;
                        let upward: bool = (right + 1) & 2 == 0;

                        let y: i32 = match upward {
                            true => self.size - 1 - vert,
                            false => vert,
                        };

                        if !self.isfunction[(y * self.size + x) as usize] && i < data.len() * 8 {
                            *self.module_mut(x, y).unwrap() =
                                get_bit(u32::from(data[i >> 3]), 7 - (i as i32 & 7));
                            i += 1;
                        }
                    }
                }
                right -= 2;
            }
            debug_assert_eq!(i, data.len() * 8);
        }
    }

    #[test]
    fn test_qr_code_version() {
        let qr = QrCode {
            version: Version::new(1),
            size: 21,
            errorcorrectionlevel: Ecc::Low,
            mask: Mask::new(0),
            modules: vec![false; 441],
            isfunction: vec![false; 441],
        };
        assert_eq!(qr.version(), Version::new(1));
    }

    #[test]
    fn test_qr_code_size() {
        let qr = QrCode {
            version: Version::new(1),
            size: 21,
            errorcorrectionlevel: Ecc::Low,
            mask: Mask::new(0),
            modules: vec![false; 441],
            isfunction: vec![false; 441],
        };
        assert_eq!(qr.size(), 21);
    }

    #[test]
    fn test_qr_code_error_correction_level() {
        let qr = QrCode {
            version: Version::new(1),
            size: 21,
            errorcorrectionlevel: Ecc::High,
            mask: Mask::new(0),
            modules: vec![false; 441],
            isfunction: vec![false; 441],
        };
        assert_eq!(qr.error_correction_level(), Ecc::High);
    }

    #[test]
    fn test_qr_code_mask() {
        let qr = QrCode {
            version: Version::new(1),
            size: 21,
            errorcorrectionlevel: Ecc::Low,
            mask: Mask::new(3),
            modules: vec![false; 441],
            isfunction: vec![false; 441],
        };
        assert_eq!(qr.mask(), Mask::new(3));
    }

    #[test]
    fn test_get_module() {
        let mut qr = QrCode {
            version: Version::new(1),
            size: 3,
            errorcorrectionlevel: Ecc::Low,
            mask: Mask::new(0),
            modules: vec![false; 9],
            isfunction: vec![false; 9],
        };

        qr.modules[4] = true;

        assert!(!qr.get_module(-1, 0));
        assert!(!qr.get_module(0, -1));
        assert!(!qr.get_module(3, 0));
        assert!(!qr.get_module(0, 3));
        assert!(!qr.get_module(0, 0));
        assert!(!qr.get_module(2, 2));

        assert!(qr.get_module(1, 1));
    }

    #[test]
    fn test_module() {
        let mut qr = QrCode {
            version: Version::new(1),
            size: 3,
            errorcorrectionlevel: Ecc::Low,
            mask: Mask::new(0),
            modules: vec![false; 9],
            isfunction: vec![false; 9],
        };

        qr.modules[4] = true;

        assert!(!qr.module(0, 0));
        assert!(!qr.module(2, 2));
        assert!(qr.module(1, 1));
    }

    #[test]
    fn test_module_mut() {
        let mut qr = QrCode {
            version: Version::new(1),
            size: 3,
            errorcorrectionlevel: Ecc::Low,
            mask: Mask::new(0),
            modules: vec![false; 9],
            isfunction: vec![false; 9],
        };

        assert!(qr.module_mut(-1, 0).is_none());
        assert!(qr.module_mut(0, -1).is_none());
        assert!(qr.module_mut(3, 0).is_none());
        assert!(qr.module_mut(0, 3).is_none());

        if let Some(module) = qr.module_mut(1, 1) {
            *module = true;
        }
        assert!(qr.module(1, 1));

        if let Some(module) = qr.module_mut(1, 1) {
            *module = false;
        }
        assert!(!qr.module(1, 1));
    }
}
