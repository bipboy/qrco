# `qrco_core`

QR Code Model 2 encoder in Rust. The crate provides high-level text and binary
encoding as well as explicit segment and version/mask control.

## Install

```toml
[dependencies]
qrco_core = "0.1"
```

## Encode text

```rust
use qrco_core::{Ecc, encode_text};

fn main() {
    let code = encode_text("Hello, QRCO!", Ecc::Medium)
        .expect("payload should fit in a QR code");
    println!("version {}, {} x {} modules",
        code.version().value(), code.size(), code.size());
}
```

`encode_binary` handles arbitrary bytes. For more control, use
`encode_segments` or `encode_segments_advanced`. See the API documentation for
segment modes, error-correction levels, and version selection.

The `spec` module exposes the QR Code standard tables and shared primitives
used by the encoder, reader, and validator. `Ecc`, `Mask`, and `Version` are
also re-exported from the crate root.

## Features

- `serde` — enables Serde support for QRCO types.

See the [project repository](https://github.com/bipboy/qrco) for the workspace
overview.

## License

Licensed under either [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT),
at your option.
