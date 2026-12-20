# Amplify ASCII

[![crates.io](https://img.shields.io/crates/v/amplify_ascii.svg)](https://crates.io/crates/amplify_ascii)
[![Docs](https://docs.rs/amplify_ascii/badge.svg)](https://docs.rs/amplify_ascii)
![Build](https://github.com/rust-amplify/amplify-str/actions/workflows/build.yml/badge.svg)
![Tests](https://github.com/rust-amplify/amplify-str/actions/workflows/test.yml/badge.svg)
![Lints](https://github.com/rust-amplify/amplify-str/actions/workflows/lint.yml/badge.svg)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](https://github.com/rust-secure-code/safety-dance/)
[![MIT licensed](https://img.shields.io/badge/license-MIT-blue.svg)](https://opensource.org/licenses/MIT)

Zero-unsafe `#![no_std]` ASCII character sets, borrowed slices, and owned strings.

## Overview

- **`AsciiCharset` & 26 character-set enums**: `AsciiChar` (`0x00..=0x7F`), `AsciiPrintable` (`0x20..=0x7E`), `AsciiGraphic` (`0x21..=0x7E`), and 23 orthogonal restricted subsets (`Dec*`, `Hex*`, `Alpha*`, `AlphaUpper*`, `AlphaLower*`, `AlphaNum*`) with O(1) lookup tables.
- **`AsciiStr<'a, C = AsciiChar, Rest = C>` & `astr!`**: Zero-allocation borrowed ASCII slices validated in `const fn` or at runtime without requiring `alloc`.
- **`AsciiString<C = AsciiChar, Rest = C>` & `ascii!`** *(feature `alloc`, enabled by default)*: Owned ASCII and restricted-subset strings wrapping `String` with zero-reallocation buffer conversions and safe mutations.
- **Zero-allocation errors**: `Copy` `InvalidAsciiChar` and `AsciiError`, plus buffer-recovering `FromAsciiError<S>`.

## Cargo Features

- `heapless` enables `HeaplessAscii<CAP, C, Rest, L>` with inline storage, optional length type `L`, and no allocator requirement.
- `alloc` *(default)*: Enables `AsciiString`, `FromAsciiError`, and `ascii!`.
- `std`: Enables `alloc` and forwards `serde_core?/std`.
- `serde`: Enables `Serialize` and zero-copy `Deserialize` via `serde_core` and `amplify_serde`.

## Rust Version

Targets Rust **1.100.0+** (`edition = "2024"`).

## License

MIT
