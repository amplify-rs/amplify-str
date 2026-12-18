// Rust language amplification library providing multiple generic trait
// implementations, type wrappers, derive macros and other language enhancements
//
// Written in 2019-2026 by
//     Dr. Maxim Orlovsky <orlovsky@lnp-bp.org>
//     Martin Habovstiak <martin.habovstiak@gmail.com>
//
// To the extent possible under law, the author(s) have dedicated all
// copyright and related and neighboring rights to this software to
// the public domain worldwide. This software is distributed without
// any warranty.
//
// You should have received a copy of the MIT License
// along with this software.
// If not, see <https://opensource.org/licenses/MIT>.

//! Umbrella `#![no_std]` crate for ASCII character sets, slices, strings, stringly conversions,
//! and `serde` helpers.
//!
//! ## Re-exports
//!
//! - [`ascii`](mod@ascii) (`amplify_ascii`) and root `no_std` ASCII types/macros:
//!   [`AsciiCharset`], [`AsciiChar`], [`AsciiPrintable`], all 23 restricted ASCII subset enums,
//!   [`AsciiStr`], [`astr!`], [`InvalidAsciiChar`], and [`AsciiError`].
//! - [`stringly`](mod@stringly) (`amplify_stringly`): Declarative macros implementing `TryFrom` and
//!   `From` across standard string representations.
#![cfg_attr(
    feature = "alloc",
    doc = "- [`AsciiString`], [`FromAsciiError`], [`ascii!`](macro@ascii), and [`s!`] *(feature `alloc`, enabled by default)*: Owned ASCII strings and `String` constructor macros."
)]
#![cfg_attr(
    not(feature = "alloc"),
    doc = "- `AsciiString`, `FromAsciiError`, `ascii!`, and `s!` *(feature `alloc`, enabled by default)*: Owned ASCII strings and `String` constructor macros."
)]
#![cfg_attr(
    feature = "serde",
    doc = "- [`serde`](mod@serde) (`amplify_serde`) *(feature `serde`)*: Zero-copy / minimal-allocation `DeserBorrowStr` and `#[serde(with = \"...\")]` helpers."
)]
#![cfg_attr(
    not(feature = "serde"),
    doc = "- `serde` (`amplify_serde`) *(feature `serde`)*: Zero-copy / minimal-allocation `DeserBorrowStr` and `#[serde(with = \"...\")]` helpers."
)]
#![no_std]

#[cfg(feature = "alloc")]
#[doc(hidden)]
pub extern crate alloc as __alloc;

#[cfg(feature = "serde")]
use serde_core as _;

mod macros;

pub use amplify_ascii as ascii;
pub use amplify_ascii::*;
#[cfg(feature = "serde")]
pub use amplify_serde as serde;
pub use amplify_stringly as stringly;
