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

//! Compile-time validated ASCII slice and string constructor macros.

/// Constructs a zero-allocation, compile-time validated [`AsciiStr<'static, C, Rest>`](crate::AsciiStr)
/// from a string literal.
///
/// Validation runs inside an inline `const { ... }` block, so invalid literals fail at **compile
/// time** even when used inside ordinary runtime `let` bindings, without requiring `alloc`.
///
/// ## Forms
///
/// - `astr!("literal")` → `AsciiStr<'static, AsciiChar, AsciiChar>` (any 7-bit ASCII)
/// - `astr!("literal", Charset)` → `AsciiStr<'static, Charset, Charset>` (homogeneous subset)
/// - `astr!("literal", First, Rest)` → `AsciiStr<'static, First, Rest>` (identifier-style subset)
///
/// ## Examples
///
/// ```
/// use amplify_ascii::{AlphaNumUnderscore, AlphaUnderscore, AsciiStr, HexLower, astr};
///
/// const HOST: AsciiStr<'static> = astr!("localhost");
/// const MAGIC: AsciiStr<'static, HexLower> = astr!("deadbeef", HexLower);
/// let ident = astr!("field_1", AlphaUnderscore, AlphaNumUnderscore);
///
/// assert_eq!(HOST, "localhost");
/// assert_eq!(MAGIC, "deadbeef");
/// assert_eq!(ident, "field_1");
/// ```
///
/// Non-ASCII characters are rejected at compile time:
///
/// ```compile_fail
/// use amplify_ascii::astr;
///
/// let _ = astr!("Ю");
/// ```
///
/// Subset violations are rejected at compile time even in `let` bindings:
///
/// ```compile_fail
/// use amplify_ascii::{HexLower, astr};
///
/// let _ = astr!("DEAD", HexLower);
/// ```
///
/// Leading-character violations in two-parameter identifier charsets are rejected at compile time:
///
/// ```compile_fail
/// use amplify_ascii::{AlphaNumUnderscore, AlphaUnderscore, astr};
///
/// let _ = astr!("1abc", AlphaUnderscore, AlphaNumUnderscore);
/// ```
#[macro_export]
macro_rules! astr {
    ($s:literal $(,)?) => {
        const { $crate::AsciiStr::<$crate::AsciiChar, $crate::AsciiChar>::from_static($s) }
    };
    ($s:literal, $c:ty $(,)?) => {
        const { $crate::AsciiStr::<$c, $c>::from_static($s) }
    };
    ($s:literal, $c:ty, $rest:ty $(,)?) => {
        const { $crate::AsciiStr::<$c, $rest>::from_static($s) }
    };
}

/// Constructs an owned, heap-allocated [`AsciiString<C, Rest>`](crate::AsciiString) from a
/// compile-time validated string literal.
///
/// Literal validation is delegated to [`astr!`], so invalid literals fail at **compile time**
/// rather than panicking at runtime. Requires the `alloc` feature (enabled by default).
///
/// ## Examples
///
/// ```
/// use amplify_ascii::{AlphaNumUnderscore, AlphaUnderscore, AsciiString, HexLower, ascii};
///
/// let host: AsciiString = ascii!("localhost");
/// let mut hex: AsciiString<HexLower> = ascii!("deadbeef", HexLower);
/// hex.push(HexLower::Zero);
/// let ident = ascii!("field_1", AlphaUnderscore, AlphaNumUnderscore);
///
/// assert_eq!(host, "localhost");
/// assert_eq!(hex, "deadbeef0");
/// assert_eq!(ident, "field_1");
/// ```
///
/// Disallowed characters fail at compile time:
///
/// ```compile_fail
/// use amplify_ascii::{HexLower, ascii};
///
/// let _ = ascii!("DEAD", HexLower);
/// ```
#[cfg(feature = "alloc")]
#[macro_export]
macro_rules! ascii {
    ($($tt:tt)+) => {
        <$crate::AsciiString<_, _> as ::core::convert::From<_>>::from($crate::astr!($($tt)+))
    };
}
