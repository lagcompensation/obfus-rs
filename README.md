# `obfus-rs`

<p style="text-align: center;">
  <img src="docs/images/banner.png" alt="obfus-rs">
</p>

[![Crates.io](https://img.shields.io/crates/v/obfus-rs.svg)](https://crates.io/crates/obfus-rs)
[![Docs.rs](https://docs.rs/obfus-rs/badge.svg)](https://docs.rs/obfus-rs)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](#license)

Compile-time data obfuscation library for Rust.

`obfus-rs` provides lightweight, allocation-free primitives for obfuscating sensitive data in Rust applications.

## Features

- **Compile-time data obfuscation:** reduces the visibility of embedded data in compiled binaries.
- **`no_std` compatible:** designed for embedded systems, kernels, and bare-metal environments.
- **Zero heap allocations:** operates without dynamic memory allocation.
- **Lightweight:** designed with minimal runtime overhead.
- **No external dependencies**

## Quick Start

String literals are obfuscated at compile time and decrypted when accessed:

```rust
use obfus::obfstr;

fn main() {
    let secret = obfstr!("super_secret_api_key");
    println!("key: {}", secret);
}
```

## Benchmarks

Runtime decryption and drop overhead scales linearly with string length in bytes (using 64-bit blocks):

| Case               | Median Time |
|--------------------|-------------|
| `obfstr/length_7`  | ~6.51 ns    |
| `obfstr/length_8`  | ~4.32 ns    |
| `obfstr/length_9`  | ~6.74 ns    |
| `obfstr/length_16` | ~14.80 ns   |
| `obfstr/length_32` | ~24.38 ns   |
| `obfstr/length_64` | ~57.48 ns   |

## Security & Limitations

> **Disclaimer:** Obfuscation is **not encryption** and does not provide cryptographic security.

- **What it helps with:** reducing the visibility of embedded literals during basic static binary inspection.
- **What it does not protect against:** determined reverse engineering, dynamic debugging, or runtime memory inspection
  while data is decrypted.
- Never rely solely on client-side obfuscation to protect high-value secrets or cryptographic keys.

## License

This project is licensed under the MIT License.

See the [LICENSE](LICENSE) file for details.