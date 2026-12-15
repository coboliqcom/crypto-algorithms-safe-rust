# crypto-algorithms-safe-rust

[![License: Unlicense](https://img.shields.io/badge/license-Unlicense%20(Public%20Domain)-blue.svg)](LICENSE)
[![Core Safety](https://img.shields.io/badge/safe__core-%23!%5Bforbid(unsafe__code)%5D-brightgreen.svg)](src/lib.rs)
[![no_std](https://img.shields.io/badge/target-no__std%20%7C%20zero%20deps-blue.svg)](Cargo.toml)
[![Tests](https://img.shields.io/badge/tests-12%2F12%20passing%20(100%25)-success.svg)](tests/upstream_tests.rs)

Deterministic, zero-dependency `#![no_std]` Rust translation of [B-Con/crypto-algorithms](https://github.com/B-Con/crypto-algorithms) — synthesized directly from the 20 upstream C99 source and test files (3,351 lines of C -> 3,891 lines of Safe Rust) with **zero manual edits** to generated `src/*.rs` modules.

> Synthesized by [DecodeIQ CodeTruth Engine](https://coboliq.com) (Air-Gapped C/C++ -> Safe Rust / Go & Mainframe Modernization on [AWS Marketplace](https://aws.amazon.com/marketplace/pp/prodview-2qyxou4u7wqls)).

## Highlights

- **Algorithmic `safe_core` Enforces `#![forbid(unsafe_code)]`**: Every cipher, hash, encoding, and test module puts its full implementation inside `pub mod safe_core` with `#![forbid(unsafe_code)]` and zero heap allocations (`#![no_std]`, zero external dependencies).
- **Zero-Edit Machine Translation**: All 20 modules (`aes`, `arcfour`, `base64`, `blowfish`, `des`, `md2`, `md5`, `rot_13`, `sha1`, `sha256` plus all 10 `*_test` suites) compile cleanly as emitted.
- **10/10 Upstream C Test Suites Pass Live**: Running the lifted `*_test_safe()` suites alongside NIST FIPS 180-4 / RFC 1321 Known Answer Tests passes 12/12 tests out of the box.
- **Optional C ABI Shims**: Each module also isolates `#[no_mangle] pub unsafe extern "C"` wrapper entrypoints outside `safe_core` for drop-in C ABI compatibility.

## Covered Algorithms (20 Modules)

| Category | Modules | Test Suite |
| :--- | :--- | :--- |
| Symmetric Block & Stream Ciphers | `aes`, `blowfish`, `des`, `arcfour` | `aes_test`, `blowfish_test`, `des_test`, `arcfour_test` |
| Cryptographic Hashes | `sha256`, `sha1`, `md5`, `md2` | `sha256_test`, `sha1_test`, `md5_test`, `md2_test` |
| Encodings | `base64`, `rot_13` | `base64_test`, `rot_13_test` |

## Build & Verify

```bash
cargo check
cargo build --release
cargo test
```

Example usage in `#![no_std]` or standard Rust:

```rust
use crypto_algorithms::sha256::safe_core::{
    sha256_final_safe, sha256_init_safe, sha256_update_safe,
};
use crypto_algorithms::sha256::SHA256_CTX;

let mut ctx = SHA256_CTX::default();
let mut digest = [0u8; 32];
sha256_init_safe(&mut ctx);
sha256_update_safe(&mut ctx, b"abc", 3);
sha256_final_safe(&mut ctx, &mut digest);
```

## Provenance & Attribution

- Original public-domain C implementations by Brad Conte (`B-Con/crypto-algorithms`).
- Deterministic C99 -> Safe Rust lifting powered by **DecodeIQ CodeTruth Engine** (`coboliq.com`).
