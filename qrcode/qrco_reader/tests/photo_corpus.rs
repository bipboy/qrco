//! Synthetic "photo" corpus: prove the detector survives realistic capture
//! degradations without committing gigabytes of fixtures.
//!
//! Real QR codes are rendered by `qrco_render` (GPU), then put through a grid of
//! filters from the `image`/`imageproc` crates - gaussian blur, sensor noise,
//! arbitrary rotation, uneven lighting and JPEG compression - that approximate a
//! phone photo. Each variant is written to a gitignored corpus directory
//! (`tests/corpus/`) for inspection and fed back through `decode_image`.
//!
//! A curated "must pass" subset (mild degradations) must always decode; the full
//! grid must clear an aggregate scannability bar. The corpus is regenerated each
//! run, so nothing large is stored in git.
//!
//! Requires a GPU adapter; skips cleanly when none is present.
#![cfg(feature = "detect")]

use std::path::PathBuf;

use image::{DynamicImage, GrayImage as ImgGray, Luma, RgbaImage, imageops};
use imageproc::geometric_transformations::{Border, Interpolation, rotate_about_center};
use imageproc::noise::gaussian_noise;

use qrco_core::{Ecc, encode_text};
use qrco_reader::detect::{GrayImage as DetGray, decode_image};
use qrco_render::finder_patterns::{Circle, FinderPatternConfig, FinderPatternShape};
use qrco_render::{BorderWidth, QrcoRender};

const PAYLOAD: &str = "https://bipboys.com";
const WHITE: (u8, u8, u8, u8) = (255, 255, 255, 255);
const CANVAS: u32 = 768;

fn gpu_available() -> bool {
    let mut ctx = vello::util::RenderContext::new();
    pollster::block_on(ctx.device(None)).is_some()
}

/// Render a QR (optionally with circular finders) to a padded grayscale base.
fn render_base(circle_finders: bool) -> ImgGray {
    let qr = encode_text(PAYLOAD, Ecc::Quartile).unwrap();
    let circle = FinderPatternConfig {
        shape: FinderPatternShape::Circle(Circle),
        color: None,
        inner_color: None,
        custom: None,
    };
    let mut r = QrcoRender {
        resolution: Some((480, 480)),
        qr_code: qr,
        background_color: Some(&WHITE),
        gradient_color: None,
        border_width: BorderWidth::new(4),
        tl_fp_config: None,
        bl_fp_config: None,
        tr_fp_config: None,
        md_config: None,
        center_image: None,
        center_image_size_percent: None,
        center_image_border_width: None,
    };
    if circle_finders {
        r.tl_fp_config = Some(&circle);
        r.tr_fp_config = Some(&circle);
        r.bl_fp_config = Some(&circle);
    }
    let (rgba, w, h) = r.render().into_rgba_buffer();
    let rgba = RgbaImage::from_raw(w, h, rgba).expect("rgba buffer");
    let small = DynamicImage::ImageRgba8(rgba).to_luma8();
    pad(&small, CANVAS)
}

/// Center `gray` on a white canvas, giving rotations room without clipping.
fn pad(gray: &ImgGray, canvas: u32) -> ImgGray {
    let mut out = ImgGray::from_pixel(canvas, canvas, Luma([255]));
    let ox = ((canvas - gray.width()) / 2) as i64;
    let oy = ((canvas - gray.height()) / 2) as i64;
    imageops::overlay(&mut out, gray, ox, oy);
    out
}

fn scale_brightness(gray: &ImgGray, factor: f32) -> ImgGray {
    ImgGray::from_fn(gray.width(), gray.height(), |x, y| {
        let v = gray.get_pixel(x, y)[0] as f32 * factor;
        Luma([v.clamp(0.0, 255.0) as u8])
    })
}

/// Smooth left→right brightness ramp down to `min_factor`.
fn gradient_light(gray: &ImgGray, min_factor: f32) -> ImgGray {
    let w = gray.width().max(2);
    ImgGray::from_fn(gray.width(), gray.height(), |x, y| {
        let t = x as f32 / (w - 1) as f32;
        let f = min_factor + (1.0 - min_factor) * t;
        Luma([(gray.get_pixel(x, y)[0] as f32 * f).clamp(0.0, 255.0) as u8])
    })
}

fn jpeg_roundtrip(gray: &ImgGray, quality: u8) -> ImgGray {
    let mut buf = std::io::Cursor::new(Vec::new());
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, quality);
    DynamicImage::ImageLuma8(gray.clone())
        .write_with_encoder(encoder)
        .expect("jpeg encode");
    image::load_from_memory(buf.get_ref())
        .expect("jpeg decode")
        .to_luma8()
}

fn rotate(gray: &ImgGray, degrees: f32) -> ImgGray {
    rotate_about_center(
        gray,
        degrees.to_radians(),
        Interpolation::Bilinear,
        Border::Constant(Luma([255])),
    )
}

/// The degradation grid applied to each base render. The `bool` marks variants
/// that must always decode (mild, realistic capture).
fn degradations(base: &ImgGray) -> Vec<(String, ImgGray, bool)> {
    vec![
        ("pristine".into(), base.clone(), true),
        ("blur_s1".into(), imageops::blur(base, 1.0), true),
        ("blur_s2_5".into(), imageops::blur(base, 2.5), false),
        ("noise_15".into(), gaussian_noise(base, 0.0, 15.0, 1), true),
        ("noise_35".into(), gaussian_noise(base, 0.0, 35.0, 2), false),
        ("rotate_10".into(), rotate(base, 10.0), true),
        ("rotate_33".into(), rotate(base, 33.0), false),
        ("rotate_45".into(), rotate(base, 45.0), false),
        ("jpeg_q40".into(), jpeg_roundtrip(base, 40), true),
        ("jpeg_q20".into(), jpeg_roundtrip(base, 20), false),
        ("dim_050".into(), scale_brightness(base, 0.5), true),
        ("gradient_040".into(), gradient_light(base, 0.4), false),
        (
            "combo_phone".into(),
            jpeg_roundtrip(
                &gaussian_noise(&imageops::blur(&rotate(base, 12.0), 1.2), 0.0, 18.0, 3),
                55,
            ),
            true,
        ),
    ]
}

fn corpus_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/corpus");
    std::fs::create_dir_all(&dir).ok();
    dir
}

fn decodes_to(gray: &ImgGray, expected: &[u8]) -> bool {
    let det = DetGray::new(
        gray.width() as usize,
        gray.height() as usize,
        gray.as_raw().clone(),
    )
    .expect("detect gray");
    matches!(decode_image(&det), Ok(d) if d.decoded.bytes == expected)
}

#[test]
fn photo_corpus_scannability() {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter available");
        return;
    }
    let dir = corpus_dir();
    let cases = [
        ("square", render_base(false)),
        ("circle", render_base(true)),
    ];

    let mut total = 0usize;
    let mut decoded = 0usize;
    let mut must_pass_failures = Vec::new();

    for (case_name, base) in &cases {
        for (name, variant, must_pass) in degradations(base) {
            total += 1;
            let ok = decodes_to(&variant, PAYLOAD.as_bytes());
            if ok {
                decoded += 1;
            } else if must_pass {
                must_pass_failures.push(format!("{case_name}_{name}"));
            }
            variant
                .save(dir.join(format!("{case_name}_{name}.png")))
                .ok();
        }
    }

    eprintln!(
        "photo corpus: {decoded}/{total} decoded ({:.0}%) → {}",
        100.0 * decoded as f32 / total as f32,
        dir.display()
    );
    assert!(
        must_pass_failures.is_empty(),
        "mild degradations must decode, but these failed: {must_pass_failures:?}"
    );
    let rate = decoded as f32 / total as f32;
    assert!(
        rate >= 0.8,
        "aggregate scannability {rate:.2} below 0.80 ({decoded}/{total})"
    );
}
