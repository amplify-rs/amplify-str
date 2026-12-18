# Amplify string helpers

![Build](https://github.com/rust-amplify/amplify-str/actions/workflows/build.yml/badge.svg)
![Tests](https://github.com/rust-amplify/amplify-str/actions/workflows/test.yml/badge.svg)
![Lints](https://github.com/rust-amplify/amplify-str/actions/workflows/lint.yml/badge.svg)
[![codecov](https://codecov.io/gh/rust-amplify/amplify-str/branch/master/graph/badge.svg)](https://codecov.io/gh/rust-amplify/amplify-str)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)
[![MIT licensed](https://img.shields.io/badge/license-MIT-blue.svg)](https://opensource.org/licenses/MIT)

`#![no_std]` Rust utilities for working with ASCII strings, restricted ASCII character sets, and string-represented ("stringly") types with zero `unsafe` code and minimal heap allocations.

## Crates

| Crate | Description | Crates.io | Docs |
| --- | --- | --- | --- |
| [`amplify_str`](.) | Top-level umbrella crate re-exporting `amplify_ascii`, `stringly_conversions`, optional `serde_str_helpers`, and `s!` | [![crates.io](https://img.shields.io/crates/v/amplify_str.svg)](https://crates.io/crates/amplify_str) | [![Docs](https://docs.rs/amplify_str/badge.svg)](https://docs.rs/amplify_str) |
| [`amplify_ascii`](./ascii) | Zero-unsafe `#![no_std]` `AsciiCharset`, 25 ASCII/subset enums, `AsciiStr`, `astr!`, `AsciiString`, and `ascii!` | [![crates.io](https://img.shields.io/crates/v/amplify_ascii.svg)](https://crates.io/crates/amplify_ascii) | [![Docs](https://docs.rs/amplify_ascii/badge.svg)](https://docs.rs/amplify_ascii) |
| [`serde_str_helpers`](./serde_str_helpers) | Zero-copy / minimal-allocation `serde` string deserialization and `Display`/`FromStr` helpers | [![crates.io](https://img.shields.io/crates/v/serde_str_helpers.svg)](https://crates.io/crates/serde_str_helpers) | [![Docs](https://docs.rs/serde_str_helpers/badge.svg)](https://docs.rs/serde_str_helpers) |
| [`stringly_conversions`](./stringly_conversions) | Zero-dependency declarative macros implementing `TryFrom` and `From` across standard string types | [![crates.io](https://img.shields.io/crates/v/stringly_conversions.svg)](https://crates.io/crates/stringly_conversions) | [![Docs](https://docs.rs/stringly_conversions/badge.svg)](https://docs.rs/stringly_conversions) |

## Quick Example

```rust
use amplify_str::{AlphaNumUnderscore, AlphaUnderscore, AsciiStr, AsciiString, HexLower, ascii, astr, s};

// Zero-allocation compile-time validated `'static` slices (works in `const` & no-alloc `no_std`):
const HOST: AsciiStr<'static> = astr!("localhost");
const MAGIC: AsciiStr<'static, HexLower> = astr!("deadbeef", HexLower);

// Owned heap-allocated ASCII strings (requires default `alloc` feature), still checked at compile time:
let mut hex: AsciiString<HexLower> = ascii!("deadbeef", HexLower);
hex.push(HexLower::Zero);
let ident: AsciiString<AlphaUnderscore, AlphaNumUnderscore> =
    ascii!("field_1", AlphaUnderscore, AlphaNumUnderscore);
let msg = s!("host={}, ident={}", HOST, ident);
```

See [`MIGRATION.md`](./MIGRATION.md) for downstream adoption tasks and legacy API migration tables.

## Rust Version

Targets Rust **1.100.0+** (Rust 2024 Edition).

## License

MIT
