# Serde string helpers

[![crates.io](https://img.shields.io/crates/v/serde_str_helpers.svg)](https://crates.io/crates/serde_str_helpers)
[![Docs](https://docs.rs/serde_str_helpers/badge.svg)](https://docs.rs/serde_str_helpers)
![Build](https://github.com/rust-amplify/amplify-str/actions/workflows/build.yml/badge.svg)
![Tests](https://github.com/rust-amplify/amplify-str/actions/workflows/test.yml/badge.svg)
![Lints](https://github.com/rust-amplify/amplify-str/actions/workflows/lint.yml/badge.svg)
[![codecov](https://codecov.io/gh/rust-amplify/amplify-str/branch/master/graph/badge.svg)](https://codecov.io/gh/rust-amplify/amplify-str)
[![MIT licensed](https://img.shields.io/badge/license-MIT-blue.svg)](https://opensource.org/licenses/MIT)

Rust `#![no_std]` crate containing helpers for using `serde` with string-represented values while avoiding unnecessary heap allocations.

## Features

- `alloc` *(enabled by default)*: Allows falling back to an owned `Cow::Owned` allocation when string decoding (such as JSON unescaping) is required.
- With `default-features = false`: Pure `#![no_std]` zero-copy string borrowing (`&'de str`) with no allocator required.
- Built directly on `serde_core` with no proc-macro build dependencies.

## `DeserBorrowStr`

When using `#[serde(try_from = "String")]` to deserialize a value that does not need to keep an owned string (e.g., an integer or identifier), `serde` always allocates a `String` even for unescaped input. Using `alloc::borrow::Cow<'de, str>` directly does not avoid this because its default `Deserialize` implementation does not borrow.

`DeserBorrowStr` borrows `&str` from the input whenever possible, and only allocates (when `alloc` is enabled) if unescaping or buffering is necessary.

## `#[serde(with = "serde_str_helpers")]`

The crate also provides `serialize` and `deserialize` functions for any type implementing `Display` and `FromStr`, formatting directly into the serializer via `Serializer::collect_str` and deserializing via `DeserBorrowStr`.

## MSRV

Minimum Supported Rust Version is **1.85.0** (Rust 2024 Edition).

## License

MIT
