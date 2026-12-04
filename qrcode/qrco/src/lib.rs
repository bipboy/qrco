use qrco_core;
#[cfg(feature = "render")]
use qrco_render;

pub use self::qrco_core::{
    DataTooLong, Ecc, Mask, QrCode, Segment, Version, compute_divisor, compute_remainder,
    encode_binary, encode_segments, encode_segments_advanced, encode_text,
};

#[cfg(feature = "render")]
pub use self::qrco_render::{
    BorderWidth, GradientColor, GradientColorKind, QrcoRender, QrcoRenderImageFormat,
    finder_patterns::{
        Circle, FinderPatternConfig, FinderPatternShape, Heptagon, Hexagon, Octagon, Pentagon,
        Rhombus, RoundedSquare, Square,
    },
    modules::{ModuleConfig, ModuleShape},
};

#[cfg(all(target_arch = "wasm32", feature = "render"))]
pub mod wasm {
    pub use qrco_core::wasm::{
        Ecc, Mask, QrCode, Segment, Version, compute_divisor, compute_remainder, encode_advanced,
        encode_binary, encode_segments, encode_segments_advanced, encode_text,
    };

    pub use qrco_render::wasm::{
        ColorStop, FinderShape, GradientConfig, GradientType, ImageFormat, ModuleShape, QrRenderer,
        generate_random_design,
    };

    pub use qrco_validator::wasm::{decode_pixels, validate_luma, validate_pixels};
}
