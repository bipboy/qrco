# `qrco_reader`

QR code decoding from a square, row-major module matrix. The decoder parses
format and version information, unmasks data, corrects Reed-Solomon errors, and
returns decoded segments and bytes.

## Install

```toml
[dependencies]
qrco_reader = "0.1"
```

## Input model

`decode_matrix` takes a `BitMatrix`, where `true` means a dark module. It does
not take a PNG or JPEG directly. Build the matrix from your own detector or
binarization pipeline:

```rust
use qrco_reader::{BitMatrix, decode_matrix};

fn decode(bits: Vec<bool>, side: usize) {
    let matrix = BitMatrix::from_bools(side, bits)
        .expect("bits must contain side * side modules");
    let decoded = decode_matrix(&matrix).expect("valid QR matrix");
    println!("{}", String::from_utf8_lossy(&decoded.bytes));
}
```

The optional `detect` feature exposes detector support. `decode_matrix_with_erasures`
also accepts per-module confidence hints to help error correction.

## License

Licensed under either [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT),
at your option.
