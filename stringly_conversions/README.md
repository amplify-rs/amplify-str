# Stringly conversions

[![crates.io](https://img.shields.io/crates/v/stringly_conversions.svg)](https://crates.io/crates/stringly_conversions)
[![Docs](https://docs.rs/stringly_conversions/badge.svg)](https://docs.rs/stringly_conversions)
![Build](https://github.com/rust-amplify/amplify-str/actions/workflows/build.yml/badge.svg)
![Tests](https://github.com/rust-amplify/amplify-str/actions/workflows/test.yml/badge.svg)
![Lints](https://github.com/rust-amplify/amplify-str/actions/workflows/lint.yml/badge.svg)
[![codecov](https://codecov.io/gh/rust-amplify/amplify-str/branch/master/graph/badge.svg)](https://codecov.io/gh/rust-amplify/amplify-str)
[![MIT licensed](https://img.shields.io/badge/license-MIT-blue.svg)](https://opensource.org/licenses/MIT)

Zero-dependency `#![no_std]` declarative macros for converting custom types to and from standard Rust string representations.

## Features

- `#![no_std]` with zero dependencies by default (`&str` conversions).
- Optional `alloc` feature enabling conversions for `String`, `Cow<'_, str>`, `Box<str>`, `Box<String>`, `Box<Cow<'_, str>>`, `Rc<str>`, `Rc<String>`, `Rc<Cow<'_, str>>`, `Arc<str>`, `Arc<String>`, and `Arc<Cow<'_, str>>`.
- Optional `serde_str_helpers` feature enabling conversions for `serde_str_helpers::DeserBorrowStr<'_>`.
- `impl_try_from_stringly!` / `impl_try_from_stringly_standard!`: Implements `TryFrom<Stringly> for YourType` where `YourType: FromStr`.
- `impl_into_stringly!` / `impl_into_stringly_standard!`: Implements `From<YourType> for Stringly` where `YourType: Display`.
- Directly supports generic instantiations (e.g., `Foo<u32>`) and module paths.

## MSRV

Minimum Supported Rust Version is **1.85.0** (Rust 2024 Edition).

## License

MIT
