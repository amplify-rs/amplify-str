# Amplify string helpers

![Build](https://github.com/rust-amplify/amplify-str/actions/workflows/build.yml/badge.svg)
![Tests](https://github.com/rust-amplify/amplify-str/actions/workflows/test.yml/badge.svg)
![Lints](https://github.com/rust-amplify/amplify-str/actions/workflows/lint.yml/badge.svg)
[![codecov](https://codecov.io/gh/rust-amplify/amplify-str/branch/master/graph/badge.svg)](https://codecov.io/gh/rust-amplify/amplify-str)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)
[![MIT licensed](https://img.shields.io/badge/license-MIT-blue.svg)](https://opensource.org/licenses/MIT)

`#![no_std]` Rust utilities for working with string-represented ("stringly") types with minimal boilerplate and heap allocations.

## Crates

| Crate | Description | Crates.io | Docs |
| --- | --- | --- | --- |
| [`serde_str_helpers`](./serde_str_helpers) | Zero-copy / minimal-allocation `serde` string deserialization and `Display`/`FromStr` helpers | [![crates.io](https://img.shields.io/crates/v/serde_str_helpers.svg)](https://crates.io/crates/serde_str_helpers) | [![Docs](https://docs.rs/serde_str_helpers/badge.svg)](https://docs.rs/serde_str_helpers) |
| [`stringly_conversions`](./stringly_conversions) | Zero-dependency declarative macros implementing `TryFrom` and `From` across standard string types | [![crates.io](https://img.shields.io/crates/v/stringly_conversions.svg)](https://crates.io/crates/stringly_conversions) | [![Docs](https://docs.rs/stringly_conversions/badge.svg)](https://docs.rs/stringly_conversions) |

## MSRV

Minimum Supported Rust Version is **1.85.0** (Rust 2024 Edition).

## License

MIT
