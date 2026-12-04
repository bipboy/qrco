# `qrco`

The high-level QRCO facade crate. It re-exports the encoder API from
`qrco_core` and, with the default `render` feature, the main rendering types
from `qrco_render`.

## Install

```toml
[dependencies]
qrco = "0.1"
```

## Encode text

```rust
use qrco::{Ecc, encode_text};

fn main() {
    let code = encode_text("https://example.com", Ecc::Medium)
        .expect("payload should fit in a QR code");
    println!("{} x {} modules", code.size(), code.size());
}
```

Use `qrco_core` directly if you need encoding without the rendering
dependencies, or disable `qrco`'s default features:

```toml
qrco = { version = "0.1", default-features = false }
```

The `render` feature is enabled by default. On `wasm32`, the `wasm` module is
available when `render` is enabled. The `web` feature enables rendering and
serialization support for web use.

See the [project repository](https://github.com/bipboy/qrco) for the workspace
overview and links to the other crates.

## License

Licensed under either [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT),
at your option.
