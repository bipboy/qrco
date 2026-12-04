//! End-to-end: a custom (SVG-derived) finder eye flows through the SVG
//! renderer. No GPU needed - the SVG path is pure CPU.

use qrco_core::{Ecc, encode_text};
use qrco_render::finder_patterns::{
    CustomFinderPath, CustomFinderPattern, FillRule, FinderPatternConfig, parse_finder_svg,
};
use qrco_render::{BorderWidth, QrcoRender};

const WHITE: (u8, u8, u8, u8) = (255, 255, 255, 255);

fn render_with_custom(custom: CustomFinderPattern) -> String {
    let qr = encode_text("https://bipboys.com", Ecc::Medium).unwrap();
    let config = FinderPatternConfig {
        custom: Some(custom),
        color: Some((10, 20, 30, 255)),
        inner_color: Some((200, 100, 50, 255)),
        ..Default::default()
    };
    let render = QrcoRender {
        resolution: Some((512, 512)),
        qr_code: qr,
        background_color: Some(&WHITE),
        gradient_color: None,
        border_width: BorderWidth::new(2),
        tl_fp_config: Some(&config),
        tr_fp_config: Some(&config),
        bl_fp_config: Some(&config),
        md_config: None,
        center_image: None,
        center_image_size_percent: None,
        center_image_border_width: None,
    };
    render.render_svg().into_string()
}

#[test]
fn custom_finder_emits_paths_with_fill_rule() {
    let marker = CustomFinderPattern {
        frame: vec![CustomFinderPath {
            d: "M 0 0 L 1 0 L 1 1 L 0 1 Z".to_string(),
            fill_rule: FillRule::NonZero,
        }],
        eye: vec![CustomFinderPath {
            d: "M 0.3 0.3 L 0.7 0.3 L 0.7 0.7 L 0.3 0.7 Z".to_string(),
            fill_rule: FillRule::EvenOdd,
        }],
    };

    let svg = render_with_custom(marker);

    // Frame is recolored by `color`, eye by `inner_color`.
    assert!(svg.contains("rgb(10,20,30)"), "frame color missing:\n{svg}");
    assert!(svg.contains("rgb(200,100,50)"), "eye color missing:\n{svg}");
    // The even-odd eye must carry its winding rule through to the SVG.
    assert!(
        svg.contains("fill-rule=\"evenodd\""),
        "evenodd rule missing:\n{svg}"
    );
}

#[test]
fn parsed_svg_marker_renders() {
    let svg_in = r##"<svg viewBox="0 0 70 70" xmlns="http://www.w3.org/2000/svg">
        <g id="frame"><rect x="0" y="0" width="70" height="70" fill="#000"/></g>
        <g id="eye"><rect x="20" y="20" width="30" height="30" fill="#000"/></g>
    </svg>"##;
    let marker = parse_finder_svg(svg_in).expect("parse marker");

    let svg_out = render_with_custom(marker);
    // Three finders, each contributing a frame + an eye path → at least 6 paths.
    let path_count = svg_out.matches("<path").count();
    assert!(
        path_count >= 6,
        "expected >=6 custom paths, got {path_count}"
    );
}
