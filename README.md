# `obfus-rs`

<p align="center">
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

## Installation

Add `obfus-rs` to your `Cargo.toml`:

```toml
[dependencies]
obfus-rs = "0.15"
```

Or via `cargo add`:

```bash
cargo add obfus-rs
```

## Quick Start

String literals are obfuscated at compile time and decrypted when accessed:

```rust
use obfus::obfstr;

fn main() {
    let secret = obfstr!("super_secret_api_key");

    println!("key: {}", secret);
}
```

## Security & Limitations

> **Disclaimer:** Obfuscation is **not encryption** and does not provide cryptographic security.

- **What it helps with:** reducing the visibility of embedded literals during basic static binary inspection.
- **What it does not protect against:** determined reverse engineering, dynamic debugging, or runtime memory inspection while data is decrypted.
- Never rely solely on client-side obfuscation to protect high-value secrets or cryptographic keys.