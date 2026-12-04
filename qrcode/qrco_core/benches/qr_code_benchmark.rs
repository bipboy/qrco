use criterion::{Criterion, criterion_group, criterion_main};
use qrco_core::{Ecc, Mask, QrCode, Version};
use std::hint::black_box;

fn benchmark_qr_code_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("QR Code Creation");

    group.bench_function("create_min_version", |b| {
        b.iter(|| {
            black_box(QrCode {
                version: Version::MIN,
                size: 21,
                errorcorrectionlevel: Ecc::Low,
                mask: Mask::new(0),
                modules: vec![false; 441],
                isfunction: vec![false; 441],
            })
        })
    });

    group.bench_function("create_max_version", |b| {
        b.iter(|| {
            black_box(QrCode {
                version: Version::MAX,
                size: 177,
                errorcorrectionlevel: Ecc::Low,
                mask: Mask::new(0),
                modules: vec![false; 31329],
                isfunction: vec![false; 31329],
            })
        })
    });

    let levels = [Ecc::Low, Ecc::Medium, Ecc::Quartile, Ecc::High];
    for level in levels {
        group.bench_function(format!("create_with_ecc_{:?}", level), |b| {
            b.iter(|| {
                black_box(QrCode {
                    version: Version::new(1),
                    size: 21,
                    errorcorrectionlevel: level,
                    mask: Mask::new(0),
                    modules: vec![false; 441],
                    isfunction: vec![false; 441],
                })
            })
        });
    }

    for mask_value in 0..8 {
        group.bench_function(format!("create_with_mask_{}", mask_value), |b| {
            b.iter(|| {
                black_box(QrCode {
                    version: Version::new(1),
                    size: 21,
                    errorcorrectionlevel: Ecc::Low,
                    mask: Mask::new(mask_value),
                    modules: vec![false; 441],
                    isfunction: vec![false; 441],
                })
            })
        });
    }

    group.finish();
}

criterion_group!(benches, benchmark_qr_code_creation);
criterion_main!(benches);
