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

//! Borrowed ASCII slice [`AsciiStr`] parameterized by character sets `<C, Rest>`.

use core::borrow::Borrow;
use core::fmt;
use core::iter::FusedIterator;
use core::marker::PhantomData;
use core::ops::{Bound, Deref, RangeBounds};

use crate::charset::{AsciiChar, AsciiCharset, InvalidAsciiChar};

/// Error returned when validating or mutating an ASCII slice or string at a specific byte offset.
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub struct AsciiError {
    /// Zero-based byte offset in the input where validation failed.
    pub pos: usize,
    /// Specific character or byte rejection cause.
    pub cause: InvalidAsciiChar,
}

impl AsciiError {
    /// Returns the number of leading bytes that were valid prior to the error (`self.pos`).
    #[inline]
    pub const fn valid_up_to(self) -> usize {
        self.pos
    }
}

impl fmt::Display for AsciiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid ASCII sequence at byte {}: {}",
            self.pos, self.cause
        )
    }
}

impl core::error::Error for AsciiError {
    #[inline]
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        Some(&self.cause)
    }
}

/// Decodes the UTF-8 scalar starting at `pos` inside a valid UTF-8 byte slice `bytes`.
///
/// Called only on the cold error path when `bytes[pos] >= 0x80` after all preceding bytes `< pos`
/// were verified to be single-byte ASCII (`< 0x80`), guaranteeing `pos` lies on a character
/// boundary.
pub(crate) const fn decode_utf8_char(bytes: &[u8], pos: usize) -> char {
    let b0 = bytes[pos];
    let code = if b0 < 0x80 {
        b0 as u32
    } else if b0 < 0xE0 {
        (((b0 & 0x1F) as u32) << 6) | ((bytes[pos + 1] & 0x3F) as u32)
    } else if b0 < 0xF0 {
        (((b0 & 0x0F) as u32) << 12)
            | (((bytes[pos + 1] & 0x3F) as u32) << 6)
            | ((bytes[pos + 2] & 0x3F) as u32)
    } else {
        (((b0 & 0x07) as u32) << 18)
            | (((bytes[pos + 1] & 0x3F) as u32) << 12)
            | (((bytes[pos + 2] & 0x3F) as u32) << 6)
            | ((bytes[pos + 3] & 0x3F) as u32)
    };
    match char::from_u32(code) {
        Some(ch) => ch,
        None => unreachable!(),
    }
}

/// Validates `s` against leading charset `C` (at byte `0`, when non-empty) and trailing charset
/// `Rest` (at bytes `1..`).
#[inline]
pub(crate) const fn validate_str<C: AsciiCharset, Rest: AsciiCharset>(
    s: &str,
) -> Result<(), AsciiError> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b >= 128 {
            return Err(AsciiError {
                pos: i,
                cause: InvalidAsciiChar::NonAsciiChar(decode_utf8_char(bytes, i)),
            });
        }
        let allowed = if i == 0 {
            C::ALLOWED[b as usize]
        } else {
            Rest::ALLOWED[b as usize]
        };
        if !allowed {
            let ch = match AsciiChar::from_byte(b) {
                Ok(ch) => ch,
                Err(cause) => return Err(AsciiError { pos: i, cause }),
            };
            let charset = if i == 0 {
                C::CHARSET_NAME
            } else {
                Rest::CHARSET_NAME
            };
            return Err(AsciiError {
                pos: i,
                cause: InvalidAsciiChar::Disallowed { ch, charset },
            });
        }
        i += 1;
    }
    Ok(())
}

/// Validates `bytes` against leading charset `C` (at byte `0`, when non-empty) and trailing
/// charset `Rest` (at bytes `1..`).
#[inline]
pub(crate) const fn validate_bytes<C: AsciiCharset, Rest: AsciiCharset>(
    bytes: &[u8],
) -> Result<(), AsciiError> {
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b >= 128 {
            return Err(AsciiError {
                pos: i,
                cause: InvalidAsciiChar::NonAsciiByte(b),
            });
        }
        let allowed = if i == 0 {
            C::ALLOWED[b as usize]
        } else {
            Rest::ALLOWED[b as usize]
        };
        if !allowed {
            let ch = match AsciiChar::from_byte(b) {
                Ok(ch) => ch,
                Err(cause) => return Err(AsciiError { pos: i, cause }),
            };
            let charset = if i == 0 {
                C::CHARSET_NAME
            } else {
                Rest::CHARSET_NAME
            };
            return Err(AsciiError {
                pos: i,
                cause: InvalidAsciiChar::Disallowed { ch, charset },
            });
        }
        i += 1;
    }
    Ok(())
}

/// Borrowed, validated ASCII string slice whose leading character (when non-empty) satisfies `C`
/// and whose remaining characters satisfy `Rest`.
///
/// With default type parameters (`AsciiStr<'a>`), any 7-bit ASCII slice (`0x00..=0x7F`) is
/// accepted. Passing one type argument (`AsciiStr<'a, HexLower>`) restricts all characters to that
/// subset, while passing two type arguments (`AsciiStr<'a, AlphaUnderscore, AlphaNumUnderscore>`)
/// models identifier-like strings with distinct leading and continuation character sets.
///
/// Construct `'static` validated slices at compile time with [`astr!`](crate::astr).
#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct AsciiStr<'a, C: AsciiCharset = AsciiChar, Rest: AsciiCharset = C> {
    pub(crate) s: &'a str,
    pub(crate) first: PhantomData<C>,
    pub(crate) rest: PhantomData<Rest>,
}

impl<'a, C: AsciiCharset, Rest: AsciiCharset> AsciiStr<'a, C, Rest> {
    /// Empty ASCII slice `""`, valid for every `<C, Rest>` combination.
    pub const EMPTY: Self = Self {
        s: "",
        first: PhantomData,
        rest: PhantomData,
    };

    /// Validates a borrowed UTF-8 `&str` against `<C, Rest>` without heap allocation.
    #[inline]
    pub const fn try_from_str(s: &'a str) -> Result<Self, AsciiError> {
        match validate_str::<C, Rest>(s) {
            Ok(()) => Ok(Self {
                s,
                first: PhantomData,
                rest: PhantomData,
            }),
            Err(err) => Err(err),
        }
    }

    /// Validates a borrowed byte slice `&[u8]` against `<C, Rest>` without heap allocation.
    #[inline]
    pub const fn try_from_bytes(bytes: &'a [u8]) -> Result<Self, AsciiError> {
        if let Err(err) = validate_bytes::<C, Rest>(bytes) {
            return Err(err);
        }
        match core::str::from_utf8(bytes) {
            Ok(s) => Ok(Self {
                s,
                first: PhantomData,
                rest: PhantomData,
            }),
            Err(_) => unreachable!(),
        }
    }

    /// Returns the underlying UTF-8 `&'a str`.
    #[inline]
    pub const fn as_str(self) -> &'a str {
        self.s
    }

    /// Returns the underlying ASCII byte slice `&'a [u8]`.
    #[inline]
    pub const fn as_bytes(self) -> &'a [u8] {
        self.s.as_bytes()
    }

    /// Returns the length of this ASCII slice in bytes (and characters).
    #[inline]
    pub const fn len(self) -> usize {
        self.s.len()
    }

    /// Returns `true` if this ASCII slice has a length of zero.
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.s.is_empty()
    }

    /// Widens this restricted ASCII slice into an unrestricted `AsciiStr<'a, AsciiChar, AsciiChar>`
    /// at zero runtime cost.
    #[inline]
    pub const fn widen_ascii(self) -> AsciiStr<'a, AsciiChar, AsciiChar> {
        AsciiStr {
            s: self.s,
            first: PhantomData,
            rest: PhantomData,
        }
    }

    /// Returns the character at `index` as an unrestricted [`AsciiChar`], or `None` if out of
    /// bounds.
    #[inline]
    pub const fn get_ascii(self, index: usize) -> Option<AsciiChar> {
        let bytes = self.s.as_bytes();
        if index < bytes.len() {
            match AsciiChar::from_byte(bytes[index]) {
                Ok(ch) => Some(ch),
                Err(_) => unreachable!(),
            }
        } else {
            None
        }
    }

    /// Returns the first character typed as `C`, or `None` if empty.
    #[inline]
    pub fn first(self) -> Option<C> {
        let b = *self.s.as_bytes().first()?;
        C::try_from(b).ok()
    }

    /// Returns an iterator yielding each character as an unrestricted [`AsciiChar`].
    #[inline]
    pub fn ascii_chars(self) -> AsciiChars<'a, AsciiChar> {
        AsciiChars {
            iter: self.s.as_bytes().iter(),
            marker: PhantomData,
        }
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> AsciiStr<'static, C, Rest> {
    /// Validates a `'static` string literal against `<C, Rest>`, panicking if invalid.
    ///
    /// Prefer [`astr!`](crate::astr), which wraps this constructor in an inline `const { ... }`
    /// block so invalid literals always fail at compile time even in runtime `let` bindings.
    #[inline]
    pub const fn from_static(s: &'static str) -> Self {
        match Self::try_from_str(s) {
            Ok(ascii) => ascii,
            Err(AsciiError {
                pos: _,
                cause: InvalidAsciiChar::NonAsciiChar(_) | InvalidAsciiChar::NonAsciiByte(_),
            }) => panic!("string literal contains non-ASCII character"),
            Err(AsciiError {
                pos: 0,
                cause: InvalidAsciiChar::Disallowed { .. },
            }) => {
                panic!("leading character in string literal is not allowed by leading AsciiCharset")
            }
            Err(AsciiError {
                pos: _,
                cause: InvalidAsciiChar::Disallowed { .. },
            }) => panic!("character in string literal is not allowed by AsciiCharset"),
        }
    }
}

impl<'a, C: AsciiCharset> AsciiStr<'a, C, C> {
    /// Returns the character at `index` typed as `C`, or `None` if out of bounds.
    #[inline]
    pub fn get(self, index: usize) -> Option<C> {
        let b = *self.s.as_bytes().get(index)?;
        C::try_from(b).ok()
    }

    /// Returns the last character typed as `C`, or `None` if empty.
    #[inline]
    pub fn last(self) -> Option<C> {
        let b = *self.s.as_bytes().last()?;
        C::try_from(b).ok()
    }

    /// Returns an iterator yielding each character typed as `C`.
    #[inline]
    pub fn chars(self) -> AsciiChars<'a, C> {
        AsciiChars {
            iter: self.s.as_bytes().iter(),
            marker: PhantomData,
        }
    }

    /// Returns a subslice over `range` without re-validating bytes, or `None` if `range` is out
    /// of bounds.
    #[inline]
    pub fn slice<R: RangeBounds<usize>>(self, range: R) -> Option<Self> {
        let start = match range.start_bound() {
            Bound::Included(&s) => s,
            Bound::Excluded(&s) => s.checked_add(1)?,
            Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            Bound::Included(&e) => e.checked_add(1)?,
            Bound::Excluded(&e) => e,
            Bound::Unbounded => self.len(),
        };
        let sub = self.s.get(start..end)?;
        Some(Self {
            s: sub,
            first: PhantomData,
            rest: PhantomData,
        })
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> Default for AsciiStr<'_, C, Rest> {
    #[inline]
    fn default() -> Self {
        Self::EMPTY
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> Deref for AsciiStr<'_, C, Rest> {
    type Target = str;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.s
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> AsRef<str> for AsciiStr<'_, C, Rest> {
    #[inline]
    fn as_ref(&self) -> &str {
        self.s
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> AsRef<[u8]> for AsciiStr<'_, C, Rest> {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.s.as_bytes()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> Borrow<str> for AsciiStr<'_, C, Rest> {
    #[inline]
    fn borrow(&self) -> &str {
        self.s
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> fmt::Display for AsciiStr<'_, C, Rest> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.s)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> fmt::Debug for AsciiStr<'_, C, Rest> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.s, f)
    }
}

impl<'a, C: AsciiCharset, Rest: AsciiCharset> From<AsciiStr<'a, C, Rest>> for &'a str {
    #[inline]
    fn from(value: AsciiStr<'a, C, Rest>) -> Self {
        value.s
    }
}

impl<'a, C: AsciiCharset, Rest: AsciiCharset> From<AsciiStr<'a, C, Rest>> for &'a [u8] {
    #[inline]
    fn from(value: AsciiStr<'a, C, Rest>) -> Self {
        value.s.as_bytes()
    }
}

impl<'a, C: AsciiCharset, Rest: AsciiCharset> TryFrom<&'a str> for AsciiStr<'a, C, Rest> {
    type Error = AsciiError;

    #[inline]
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        Self::try_from_str(value)
    }
}

impl<'a, C: AsciiCharset, Rest: AsciiCharset> TryFrom<&'a [u8]> for AsciiStr<'a, C, Rest> {
    type Error = AsciiError;

    #[inline]
    fn try_from(value: &'a [u8]) -> Result<Self, Self::Error> {
        Self::try_from_bytes(value)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<str> for AsciiStr<'_, C, Rest> {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        self.s == other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<&str> for AsciiStr<'_, C, Rest> {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.s == *other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<AsciiStr<'_, C, Rest>> for str {
    #[inline]
    fn eq(&self, other: &AsciiStr<'_, C, Rest>) -> bool {
        self == other.s
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<AsciiStr<'_, C, Rest>> for &str {
    #[inline]
    fn eq(&self, other: &AsciiStr<'_, C, Rest>) -> bool {
        *self == other.s
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<[u8]> for AsciiStr<'_, C, Rest> {
    #[inline]
    fn eq(&self, other: &[u8]) -> bool {
        self.s.as_bytes() == other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<&[u8]> for AsciiStr<'_, C, Rest> {
    #[inline]
    fn eq(&self, other: &&[u8]) -> bool {
        self.s.as_bytes() == *other
    }
}

#[cfg(feature = "serde")]
impl<C: AsciiCharset, Rest: AsciiCharset> serde_core::Serialize for AsciiStr<'_, C, Rest> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde_core::Serializer,
    {
        serializer.serialize_str(self.s)
    }
}

#[cfg(feature = "serde")]
impl<'de: 'a, 'a, C: AsciiCharset, Rest: AsciiCharset> serde_core::Deserialize<'de>
    for AsciiStr<'a, C, Rest>
{
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde_core::Deserializer<'de>,
    {
        let borrowed: &'de str = serde_core::Deserialize::deserialize(deserializer)?;
        Self::try_from_str(borrowed).map_err(serde_core::de::Error::custom)
    }
}

/// Iterator over the typed [`AsciiCharset`] characters of a homogeneous [`AsciiStr`] or
/// `AsciiString`.
#[derive(Clone, Debug)]
pub struct AsciiChars<'a, C: AsciiCharset = AsciiChar> {
    pub(crate) iter: core::slice::Iter<'a, u8>,
    pub(crate) marker: PhantomData<C>,
}

impl<'a, C: AsciiCharset> AsciiChars<'a, C> {
    /// Views the remaining unconsumed characters as a `&'a str`.
    #[inline]
    pub fn as_str(&self) -> &'a str {
        match core::str::from_utf8(self.iter.as_slice()) {
            Ok(s) => s,
            Err(_) => unreachable!(),
        }
    }
}

impl<C: AsciiCharset> Iterator for AsciiChars<'_, C> {
    type Item = C;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let &b = self.iter.next()?;
        C::try_from(b).ok()
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }

    #[inline]
    fn count(self) -> usize {
        self.iter.count()
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        let &b = self.iter.nth(n)?;
        C::try_from(b).ok()
    }

    #[inline]
    fn last(mut self) -> Option<Self::Item> {
        self.next_back()
    }
}

impl<C: AsciiCharset> DoubleEndedIterator for AsciiChars<'_, C> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        let &b = self.iter.next_back()?;
        C::try_from(b).ok()
    }

    #[inline]
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        let &b = self.iter.nth_back(n)?;
        C::try_from(b).ok()
    }
}

impl<C: AsciiCharset> ExactSizeIterator for AsciiChars<'_, C> {
    #[inline]
    fn len(&self) -> usize {
        self.iter.len()
    }
}

impl<C: AsciiCharset> FusedIterator for AsciiChars<'_, C> {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::astr;
    use crate::charset::{AlphaNumUnderscore, AlphaUnderscore, AsciiPrintable, HexLower};

    const CONST_HOST: AsciiStr<'static> = astr!("localhost");
    const CONST_HEX: AsciiStr<'static, HexLower> = astr!("deadbeef", HexLower);
    const CONST_IDENT: AsciiStr<'static, AlphaUnderscore, AlphaNumUnderscore> =
        astr!("_field_1", AlphaUnderscore, AlphaNumUnderscore);

    #[test]
    fn const_and_let_astr() {
        assert_eq!(CONST_HOST, "localhost");
        assert_eq!(CONST_HEX, "deadbeef");
        assert_eq!(CONST_IDENT, "_field_1");

        let empty: AsciiStr<'_, HexLower> = astr!("", HexLower);
        assert!(empty.is_empty());
        assert_eq!(empty, AsciiStr::default());

        let widened: AsciiStr<'_> = CONST_HEX.widen_ascii();
        assert_eq!(widened, "deadbeef");
        assert_eq!(CONST_HEX.first(), Some(HexLower::d));
        assert_eq!(CONST_HEX.last(), Some(HexLower::f));
        assert_eq!(CONST_HEX.get(1), Some(HexLower::e));
        assert_eq!(CONST_HEX.get_ascii(0), Some(AsciiChar::d));
        assert_eq!(CONST_HEX.slice(2..6).unwrap(), "adbe");

        let mut chars = CONST_HEX.chars();
        assert_eq!(chars.len(), 8);
        assert_eq!(chars.next(), Some(HexLower::d));
        assert_eq!(chars.next_back(), Some(HexLower::f));
        assert_eq!(chars.as_str(), "eadbee");
    }

    #[test]
    fn multibyte_utf8_and_raw_bytes_errors() {
        assert_eq!(
            AsciiStr::<AsciiChar>::try_from_str("Юникод"),
            Err(AsciiError {
                pos: 0,
                cause: InvalidAsciiChar::NonAsciiChar('Ю'),
            })
        );
        assert_eq!(
            AsciiStr::<AsciiChar>::try_from_str("Uникод"),
            Err(AsciiError {
                pos: 1,
                cause: InvalidAsciiChar::NonAsciiChar('н'),
            })
        );
        let err = AsciiStr::<AsciiPrintable>::try_from_str("añb").unwrap_err();
        assert_eq!(err.valid_up_to(), 1);
        assert_eq!(
            err,
            AsciiError {
                pos: 1,
                cause: InvalidAsciiChar::NonAsciiChar('ñ'),
            }
        );
        // 3-byte and 4-byte UTF-8 scalars
        assert_eq!(
            AsciiStr::<AsciiChar>::try_from_str("a€b"),
            Err(AsciiError {
                pos: 1,
                cause: InvalidAsciiChar::NonAsciiChar('€'),
            })
        );
        assert_eq!(
            AsciiStr::<AsciiChar>::try_from_str("ab🦀"),
            Err(AsciiError {
                pos: 2,
                cause: InvalidAsciiChar::NonAsciiChar('🦀'),
            })
        );

        // Raw high byte
        assert_eq!(
            AsciiStr::<AsciiChar>::try_from_bytes(b"ok\xFF"),
            Err(AsciiError {
                pos: 2,
                cause: InvalidAsciiChar::NonAsciiByte(0xFF),
            })
        );

        // Disallowed leading vs continuation charset
        assert_eq!(
            AsciiStr::<AlphaUnderscore, AlphaNumUnderscore>::try_from_str("1abc"),
            Err(AsciiError {
                pos: 0,
                cause: InvalidAsciiChar::Disallowed {
                    ch: AsciiChar::One,
                    charset: "AlphaUnderscore",
                },
            })
        );
        assert_eq!(
            AsciiStr::<AlphaUnderscore, AlphaNumUnderscore>::try_from_str("a-bc"),
            Err(AsciiError {
                pos: 1,
                cause: InvalidAsciiChar::Disallowed {
                    ch: AsciiChar::Dash,
                    charset: "AlphaNumUnderscore",
                },
            })
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn borrowed_serde_no_alloc() {
        let input = "\"deadbeef\"";
        let s: AsciiStr<'_, HexLower> = serde_json::from_str(input).unwrap();
        assert_eq!(s, "deadbeef");
        // Verify zero-copy pointer into `input`
        assert_eq!(s.as_ptr(), input[1..9].as_ptr());

        assert!(serde_json::from_str::<AsciiStr<'_, HexLower>>("\"DEADBEEF\"").is_err());
    }
}
