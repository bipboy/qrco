use qrco::{GradientColor, Heptagon, Rhombus, RoundedSquare};
use qrco_core::{Ecc, Mask, QrCode, Segment, Version, encode_segments_advanced};
use qrco_render::{
    QrcoRender,
    finder_patterns::{FinderPatternConfig, FinderPatternShape},
    modules::ModuleShape,
};

#[tokio::main]
async fn main() {
    let code = generate_qrcode().unwrap();

    let _ = QrcoRender::render_svg(&QrcoRender {
        qr_code: code.clone(),
        center_image: None,
        center_image_size_percent: None,
        center_image_border_width: None,
        resolution: Some((1024, 1024)),
        background_color: Some(&(155, 155, 255, 100)),
        gradient_color: Some(GradientColor {
            stops: vec![(100, 155, 050, 255), (10, 17, 180, 255)],
            kind: qrco_render::GradientColorKind::Radial(290.),
        }),
        border_width: 1.into(),
        tl_fp_config: Some(&FinderPatternConfig {
            shape: FinderPatternShape::RoundedSquare(RoundedSquare { corner_radii: None }),
            color: None,
            inner_color: None,
            custom: None,
        }),
        bl_fp_config: Some(&FinderPatternConfig {
            shape: FinderPatternShape::Rhombus(Rhombus),
            color: None,
            inner_color: None,
            custom: None,
        }),
        tr_fp_config: Some(&FinderPatternConfig {
            shape: FinderPatternShape::Heptagon(Heptagon),
            color: None,
            inner_color: None,
            custom: None,
        }),
        md_config: Some(&qrco_render::modules::ModuleConfig {
            md_shape: Some(ModuleShape::RoundedSquare),
            md_color: Some((0, 0, 0, 255)), // Black, but gradient should override
            ..Default::default()
        }),
    })
    .write_to_file("../outputs/out.svg");

    let _ = QrcoRender::render(&QrcoRender {
        qr_code: code,
        center_image: None,
        center_image_size_percent: None,
        center_image_border_width: None,
        resolution: Some((1024, 1024)),
        background_color: Some(&(155, 155, 255, 100)),
        gradient_color: Some(GradientColor {
            stops: vec![(100, 155, 050, 255), (10, 17, 180, 255)],
            kind: qrco_render::GradientColorKind::Linear(0.0),
        }),
        border_width: 1.into(),
        tl_fp_config: Some(&FinderPatternConfig {
            shape: FinderPatternShape::RoundedSquare(RoundedSquare { corner_radii: None }),
            color: None,
            inner_color: None,
            custom: None,
        }),
        bl_fp_config: Some(&FinderPatternConfig {
            shape: FinderPatternShape::Rhombus(Rhombus),
            color: None,
            inner_color: None,
            custom: None,
        }),
        tr_fp_config: Some(&FinderPatternConfig {
            shape: FinderPatternShape::Heptagon(Heptagon),
            color: None,
            inner_color: None,
            custom: None,
        }),
        md_config: Some(&qrco_render::modules::ModuleConfig {
            md_shape: Some(ModuleShape::RoundedSquare),
            md_color: Some((0, 0, 0, 255)), // Black, but gradient should override
            ..Default::default()
        }),
    })
    .write_to_file(
        Some("../outputs/out"),
        qrco_render::QrcoRenderImageFormat::Jpeg,
    );
}

pub fn generate_qrcode() -> Result<QrCode, anyhow::Error> {
    let segs = Segment::make_segments("https://www.bipboys.com/, Bipboys Master Tealon");

    let qr = encode_segments_advanced(
        &segs,
        Ecc::Medium,
        Version::new(5),
        Version::new(20),
        Some(Mask::new(2)),
        false,
    )
    .unwrap();

    Ok(qr)
}
