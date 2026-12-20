// Rust language amplification library providing multiple generic trait
// implementations, type wrappers, derive macros and other language enhancements
//
// Written in 2019-2026 by
//     Dr. Maxim Orlovsky <orlovsky@lnp-bp.org>
//
// To the extent possible under law, the author(s) have dedicated all
// copyright and related and neighboring rights to this software to
// the public domain worldwide. This software is distributed without
// any warranty.
//
// You should have received a copy of the MIT License
// along with this software.
// If not, see <https://opensource.org/licenses/MIT>.

//! Safe `#![no_std]` ASCII character sets, slices, and strings.
//!
//! `amplify_ascii` provides a unified generic ASCII model parameterized by [`AsciiCharset`]:
//!
//! - [`AsciiChar`] (`0x00..=0x7F`), [`AsciiPrintable`] (`0x20..=0x7E`), [`AsciiGraphic`] (`0x21..=0x7E`), and 23 orthogonal
//!   restricted ASCII subset enums in [`charset`].
//! - [`AsciiStr<'a, C = AsciiChar, Rest = C>`](AsciiStr) and [`astr!`] for zero-allocation,
//!   compile-time or runtime validated ASCII slices in allocator-free `#![no_std]` environments.
//! - The `heapless` feature provides owned, fixed-capacity `HeaplessAscii` without an allocator.
//! - Zero-allocation `Copy` error types [`InvalidAsciiChar`] and [`AsciiError`].
#![cfg_attr(
    feature = "alloc",
    doc = "- [`AsciiString<C = AsciiChar, Rest = C>`](AsciiString), [`FromAsciiError`], and [`ascii!`] for owned, heap-allocated ASCII and restricted-subset strings."
)]
#![cfg_attr(
    not(feature = "alloc"),
    doc = "- `AsciiString<C = AsciiChar, Rest = C>`, `FromAsciiError`, and `ascii!` (when the `alloc` feature is enabled) for owned, heap-allocated ASCII and restricted-subset strings."
)]
#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(all(feature = "serde", not(feature = "alloc")))]
use amplify_serde as _;

pub mod charset;
#[cfg(feature = "heapless")]
mod fixed;
#[cfg(feature = "heapless")]
pub use fixed::{HeaplessAscii, HeaplessAsciiError};
mod macros;
mod str;
#[cfg(feature = "alloc")]
mod string;

pub use charset::*;
pub use str::{AsciiChars, AsciiError, AsciiStr};
#[cfg(feature = "alloc")]
pub use string::{AsciiString, FromAsciiError};
