# `qrco_validator`

Check whether a styled QR image can be read and get structured diagnostics.
The validator accepts an 8-bit luma or RGBA buffer, its dimensions, the expected
payload, and `DesignMeta` describing design facts such as logo coverage or
finder-shape risk.

The returned `ValidationReport` includes scanability, payload match, measured
contrast, error-correction information, and warnings. Validation runs a detector
and decoder over the supplied pixels; it does not depend on a particular
rendering API.

## Install

```toml
[dependencies]
qrco_validator = "0.1"
```

Use `validate` for luma input and `validate_rgba` for RGBA input. The crate also
provides WebAssembly bindings on `wasm32`.

See the [project repository](https://github.com/bipboy/qrco) for the workspace
overview.

## License

Licensed under either [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT),
at your option.
