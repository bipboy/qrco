# `qrco_render`

Render a `qrco_core::QrCode` as SVG or a raster image. Styling includes module
and finder-pattern shapes, colors, gradients, borders, and a center image.

## Render gallery

Examples produced with `qrco_render`, with the custom finder marker first.

<table>
  <tr>
    <td align="center"><strong>Custom finder marker</strong><br><img src="https://raw.githubusercontent.com/bipboy/qrco/master/assets/custom-finder-marker.png" alt="QR code with a custom finder marker" width="180"></td>
    <td align="center"><strong>Heart-shaped modules</strong><br><img src="https://raw.githubusercontent.com/bipboy/qrco/master/assets/qrcode(7).png" alt="QR code with heart-shaped modules and colored finders" width="180"></td>
    <td align="center"><strong>Green on black</strong><br><img src="https://raw.githubusercontent.com/bipboy/qrco/master/assets/qrcode(6).png" alt="QR code with green modules on a black background" width="180"></td>
  </tr>
  <tr>
    <td align="center"><strong>Star modules</strong><br><img src="https://raw.githubusercontent.com/bipboy/qrco/master/assets/qrcode(5).png" alt="QR code with star-shaped modules" width="180"></td>
    <td align="center"><strong>Hexagonal modules</strong><br><img src="https://raw.githubusercontent.com/bipboy/qrco/master/assets/qrcode(4).png" alt="QR code with hexagonal modules and green finders" width="180"></td>
    <td align="center"><strong>Rounded modules</strong><br><img src="https://raw.githubusercontent.com/bipboy/qrco/master/assets/qrcode(3).png" alt="QR code with rounded modules and finders" width="180"></td>
  </tr>
  <tr>
    <td align="center"><strong>Teardrop modules</strong><br><img src="https://raw.githubusercontent.com/bipboy/qrco/master/assets/qrcode(2).png" alt="QR code with teardrop-shaped modules" width="180"></td>
    <td align="center"><strong>Octagonal modules</strong><br><img src="https://raw.githubusercontent.com/bipboy/qrco/master/assets/qrcode(1).png" alt="QR code with octagonal modules and finders" width="180"></td>
    <td align="center"><strong>PNG output</strong><br><img src="https://raw.githubusercontent.com/bipboy/qrco/master/assets/qrcode.png" alt="QR code rendered as PNG" width="180"></td>
  </tr>
  <tr>
    <td align="center"><strong>JPEG output</strong><br><img src="https://raw.githubusercontent.com/bipboy/qrco/master/assets/qrcode.jpg" alt="QR code rendered as JPEG" width="180"></td>
    <td></td>
    <td></td>
  </tr>
</table>

## Install

```toml
[dependencies]
qrco_core = "0.1"
qrco_render = "0.1"
```

## Render SVG

```rust
use qrco_core::{Ecc, encode_text};
use qrco_render::{BorderWidth, QrcoRender};

fn main() {
    let qr_code = encode_text("https://example.com", Ecc::Medium)
        .expect("payload should fit in a QR code");
    let white = (255, 255, 255, 255);
    let svg = QrcoRender {
        resolution: Some((512, 512)),
        qr_code,
        background_color: Some(&white),
        gradient_color: None,
        border_width: BorderWidth::new(2),
        tl_fp_config: None,
        bl_fp_config: None,
        tr_fp_config: None,
        md_config: None,
        center_image: None,
        center_image_size_percent: None,
        center_image_border_width: None,
    }
    .render_svg()
    .into_string();

    std::fs::write("qrco.svg", svg).expect("write SVG");
}
```

SVG rendering is available through `render_svg`. Raster rendering uses Vello
and may require a working graphics adapter on the target system.

## License

Licensed under either [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT),
at your option.
