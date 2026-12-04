<p align="center">
  <img src="assets/logo.svg" alt="QRCO logo" width="180">
</p>

<h1 align="center">QRCO</h1>

<p align="center">
  A Rust toolkit for creating, rendering, decoding, and checking QR codes.
</p>

<p align="center">
  <a href="https://github.com/bipboy/qrco/actions/workflows/ci.yml">
    <img src="https://github.com/bipboy/qrco/actions/workflows/ci.yml/badge.svg" alt="CI">
  </a>
  <a href="https://github.com/bipboy/qrco#license">
    <img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue" alt="License: MIT OR Apache-2.0">
  </a>
  <img src="https://img.shields.io/badge/MSRV-1.100-blue" alt="MSRV: 1.100">
  <img src="https://img.shields.io/badge/edition-2024-blue" alt="Rust edition: 2024">
</p>

QRCO includes a Rust API, a browser-facing WebAssembly crate, and a web editor.

## What it provides

- QR Code Model 2 encoding, with text, binary, and explicit-segment APIs.
- Styled QR rendering to SVG and raster output, including configurable modules,
  finder patterns, gradients, and a center image.
- Decoding from a known module matrix. The optional `detect` feature in
  `qrco_reader` adds detector support; `qrco_reader` is not simply an image-file
  decoder by default.
- Scanability validation for luma or RGBA pixels, with a structured report and
  warnings.
- WebAssembly bindings for browser use.

## Render gallery

Examples of finder patterns, module shapes, colors, and output formats. The
custom finder marker example is shown first.

<table>
  <tr>
    <td align="center"><strong>Custom finder marker</strong><br><img src="assets/custom-finder-marker.png" alt="QR code with a custom finder marker" width="180"></td>
    <td align="center"><strong>Heart-shaped modules</strong><br><img src="assets/qrcode(7).png" alt="QR code with heart-shaped modules and colored finders" width="180"></td>
    <td align="center"><strong>Green on black</strong><br><img src="assets/qrcode(6).png" alt="QR code with green modules on a black background" width="180"></td>
  </tr>
  <tr>
    <td align="center"><strong>Star modules</strong><br><img src="assets/qrcode(5).png" alt="QR code with star-shaped modules" width="180"></td>
    <td align="center"><strong>Hexagonal modules</strong><br><img src="assets/qrcode(4).png" alt="QR code with hexagonal modules and green finders" width="180"></td>
    <td align="center"><strong>Rounded modules</strong><br><img src="assets/qrcode(3).png" alt="QR code with rounded modules and finders" width="180"></td>
  </tr>
  <tr>
    <td align="center"><strong>Teardrop modules</strong><br><img src="assets/qrcode(2).png" alt="QR code with teardrop-shaped modules" width="180"></td>
    <td align="center"><strong>Octagonal modules</strong><br><img src="assets/qrcode(1).png" alt="QR code with octagonal modules and finders" width="180"></td>
    <td align="center"><strong>PNG output</strong><br><img src="assets/qrcode.png" alt="QR code rendered as PNG" width="180"></td>
  </tr>
  <tr>
    <td align="center"><strong>JPEG output</strong><br><img src="assets/qrcode.jpg" alt="QR code rendered as JPEG" width="180"></td>
    <td></td>
    <td></td>
  </tr>
</table>

## Quick start

Add the facade crate:

```toml
[dependencies]
qrco = "0.1"
```

Encode text:

```rust
use qrco::{Ecc, encode_text};

fn main() {
    let code = encode_text("https://example.com", Ecc::Medium)
        .expect("payload should fit in a QR code");
    println!("QR dimensions: {} x {} modules", code.size(), code.size());
}
```

If you only need encoding and want to avoid the renderer dependency tree, use
`qrco_core` directly. See the crate READMEs below for package-specific APIs.

## Crates

| Crate | Purpose |
| --- | --- |
| [`qrco`](qrcode/qrco/README.md) | High-level facade for encoding and rendering |
| [`qrco_core`](qrcode/qrco_core/README.md) | QR encoder and shared QR standard types and tables |
| [`qrco_reader`](qrcode/qrco_reader/README.md) | Decoder for QR module matrices |
| [`qrco_render`](qrcode/qrco_render/README.md) | SVG and raster rendering |
| [`qrco_validator`](qrcode/qrco_validator/README.md) | Scanability checks and diagnostics |
| [`qrco_wasm`](editor/wasm-qrcode/README.md) | WebAssembly bindings (built with `wasm-pack`, not published to crates.io) |

The Rust library crates are published individually. The `qrco` facade enables
rendering by default; disable its default features to use the encoder without
the renderer dependency tree. `qrco_wasm` is a workspace-only crate for the
browser build and is not published to crates.io.

## Browser editor

The browser editor source is in [`editor/web`](editor/web). Its package scripts
include the WebAssembly build and local development commands.

## Development

Run the Rust workspace checks from the repository root:

```sh
cargo fmt --all -- --check
cargo test --workspace
```

The renderer's raster path uses Vello and may require a working graphics
adapter. SVG rendering is available separately.

## Project status

The crates are at version `0.1.0`. APIs and package boundaries may change before
a `1.0` release.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or the
[MIT license](LICENSE-MIT), at your option. Third-party assets may have separate
license terms; see their accompanying notices.
