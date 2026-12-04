use qrco_core::{Ecc, Mask, QrCode, Version};

#[test]
fn test_qr_code_creation() {
    let qr = QrCode {
        version: Version::new(1),
        size: 21,
        errorcorrectionlevel: Ecc::Low,
        mask: Mask::new(0),
        modules: vec![false; 441],
        isfunction: vec![false; 441],
    };

    assert_eq!(qr.version(), Version::new(1));
    assert_eq!(qr.size(), 21);
    assert_eq!(qr.error_correction_level(), Ecc::Low);
    assert_eq!(qr.mask(), Mask::new(0));
}

#[test]
fn test_qr_code_versions() {
    let qr_min = QrCode {
        version: Version::MIN,
        size: 21,
        errorcorrectionlevel: Ecc::Low,
        mask: Mask::new(0),
        modules: vec![false; 441],
        isfunction: vec![false; 441],
    };
    assert_eq!(qr_min.version(), Version::MIN);
    assert_eq!(qr_min.size(), 21);

    let qr_max = QrCode {
        version: Version::MAX,
        size: 177,
        errorcorrectionlevel: Ecc::Low,
        mask: Mask::new(0),
        modules: vec![false; 31329],
        isfunction: vec![false; 31329],
    };
    assert_eq!(qr_max.version(), Version::MAX);
    assert_eq!(qr_max.size(), 177);

    let qr_mid = QrCode {
        version: Version::new(20),
        size: 97,
        errorcorrectionlevel: Ecc::Low,
        mask: Mask::new(0),
        modules: vec![false; 9409],
        isfunction: vec![false; 9409],
    };
    assert_eq!(qr_mid.version(), Version::new(20));
    assert_eq!(qr_mid.size(), 97);
}

#[test]
fn test_qr_code_error_correction_levels() {
    let levels = [Ecc::Low, Ecc::Medium, Ecc::Quartile, Ecc::High];

    for level in levels {
        let qr = QrCode {
            version: Version::new(1),
            size: 21,
            errorcorrectionlevel: level,
            mask: Mask::new(0),
            modules: vec![false; 441],
            isfunction: vec![false; 441],
        };
        assert_eq!(qr.error_correction_level(), level);
    }
}

#[test]
fn test_qr_code_masks() {
    for mask_value in 0..8 {
        let qr = QrCode {
            version: Version::new(1),
            size: 21,
            errorcorrectionlevel: Ecc::Low,
            mask: Mask::new(mask_value),
            modules: vec![false; 441],
            isfunction: vec![false; 441],
        };
        assert_eq!(qr.mask(), Mask::new(mask_value));
    }
}

#[test]
fn test_qr_code_size_calculation() {
    let test_cases = [
        (1, 21),
        (2, 25),
        (3, 29),
        (4, 33),
        (5, 37),
        (10, 57),
        (20, 97),
        (30, 137),
        (40, 177),
    ];

    for (version, expected_size) in test_cases {
        let qr = QrCode {
            version: Version::new(version),
            size: expected_size,
            errorcorrectionlevel: Ecc::Low,
            mask: Mask::new(0),
            modules: vec![false; (expected_size * expected_size) as usize],
            isfunction: vec![false; (expected_size * expected_size) as usize],
        };
        assert_eq!(qr.size(), expected_size);
        assert_eq!(qr.modules.len(), (expected_size * expected_size) as usize);
    }
}

#[test]
fn test_qr_code_combined_parameters() {
    let test_cases = [
        (Version::new(1), Ecc::Low, Mask::new(0)),
        (Version::new(1), Ecc::High, Mask::new(7)),
        (Version::new(20), Ecc::Medium, Mask::new(3)),
        (Version::new(40), Ecc::Quartile, Mask::new(5)),
    ];

    for (version, ecc, mask) in test_cases {
        let size = version.value() as i32 * 4 + 17;
        let qr = QrCode {
            version,
            size,
            errorcorrectionlevel: ecc,
            mask,
            modules: vec![false; (size * size) as usize],
            isfunction: vec![false; (size * size) as usize],
        };

        assert_eq!(qr.version(), version);
        assert_eq!(qr.size(), size);
        assert_eq!(qr.error_correction_level(), ecc);
        assert_eq!(qr.mask(), mask);
    }
}
