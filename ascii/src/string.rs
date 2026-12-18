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

//! Owned heap-allocated ASCII string [`AsciiString`] parameterized by character sets `<C, Rest>`.

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::collections::TryReserveError;
use alloc::rc::Rc;
use alloc::string::String;
#[cfg(target_has_atomic = "ptr")]
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::borrow::Borrow;
use core::fmt;
use core::marker::PhantomData;
use core::ops::Deref;
use core::str::FromStr;

use crate::charset::{AsciiChar, AsciiCharset, InvalidAsciiChar};
use crate::str::{AsciiChars, AsciiError, AsciiStr, validate_bytes, validate_str};

/// Error returned when converting an owned buffer `S` (such as [`String`] or [`Vec<u8>`]) into
/// [`AsciiString`] fails, preserving the original buffer alongside the [`AsciiError`].
#[derive(Clone, Eq, PartialEq, Debug)]
pub struct FromAsciiError<S> {
    /// Original owned input buffer recovered without reallocation.
    pub source: S,
    /// Details of the ASCII or character-set validation failure.
    pub error: AsciiError,
}

impl<S> FromAsciiError<S> {
    /// Returns the underlying [`AsciiError`].
    #[inline]
    pub const fn ascii_error(&self) -> AsciiError {
        self.error
    }

    /// Returns a shared reference to the unconsumed input buffer.
    #[inline]
    pub const fn as_source(&self) -> &S {
        &self.source
    }

    /// Consumes this error, returning the original owned buffer `S`.
    #[inline]
    pub fn into_source(self) -> S {
        self.source
    }
}

impl<S> fmt::Display for FromAsciiError<S> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.error, f)
    }
}

impl<S: fmt::Debug> core::error::Error for FromAsciiError<S> {
    #[inline]
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        Some(&self.error)
    }
}

impl<S> From<FromAsciiError<S>> for AsciiError {
    #[inline]
    fn from(err: FromAsciiError<S>) -> Self {
        err.error
    }
}

/// Owned, heap-allocated ASCII string whose leading character (when non-empty) satisfies `C` and
/// whose remaining characters satisfy `Rest`.
///
/// - `AsciiString` (`AsciiString<AsciiChar>`) accepts any 7-bit ASCII string (`0x00..=0x7F`).
/// - `AsciiString<AsciiPrintable>` restricts characters to printable ASCII (`0x20..=0x7E`).
/// - `AsciiString<HexLower>` restricts characters to lowercase hexadecimal (`0-9a-f`).
/// - `AsciiString<AlphaUnderscore, AlphaNumUnderscore>` models identifier strings where the
///   leading character cannot be a digit.
///
/// Construct owned compile-time validated literals with [`ascii!`](crate::ascii).
#[derive(Clone, Default, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct AsciiString<C: AsciiCharset = AsciiChar, Rest: AsciiCharset = C> {
    s: String,
    first: PhantomData<C>,
    rest: PhantomData<Rest>,
}

impl<C: AsciiCharset, Rest: AsciiCharset> AsciiString<C, Rest> {
    /// Creates an empty [`AsciiString`] without allocating.
    #[inline]
    pub const fn new() -> Self {
        Self {
            s: String::new(),
            first: PhantomData,
            rest: PhantomData,
        }
    }

    /// Creates an empty [`AsciiString`] pre-allocated with at least `capacity` bytes.
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            s: String::with_capacity(capacity),
            first: PhantomData,
            rest: PhantomData,
        }
    }

    /// Validates an owned [`String`] against `<C, Rest>` without reallocating its buffer.
    #[inline]
    pub fn from_string(s: String) -> Result<Self, FromAsciiError<String>> {
        match validate_str::<C, Rest>(&s) {
            Ok(()) => Ok(Self {
                s,
                first: PhantomData,
                rest: PhantomData,
            }),
            Err(error) => Err(FromAsciiError { source: s, error }),
        }
    }

    /// Validates an owned [`Vec<u8>`] against `<C, Rest>` and converts it into [`AsciiString`]
    /// without reallocating.
    #[inline]
    pub fn from_utf8(bytes: Vec<u8>) -> Result<Self, FromAsciiError<Vec<u8>>> {
        if let Err(error) = validate_bytes::<C, Rest>(&bytes) {
            return Err(FromAsciiError {
                source: bytes,
                error,
            });
        }
        match String::from_utf8(bytes) {
            Ok(s) => Ok(Self {
                s,
                first: PhantomData,
                rest: PhantomData,
            }),
            Err(_) => unreachable!(),
        }
    }

    /// Validates `s` against `<C, Rest>` before allocating an owned [`AsciiString`].
    #[inline]
    pub fn try_from_str(s: &str) -> Result<Self, AsciiError> {
        let valid = AsciiStr::<C, Rest>::try_from_str(s)?;
        Ok(Self::from(valid))
    }

    /// Validates `bytes` against `<C, Rest>` before allocating an owned [`AsciiString`].
    #[inline]
    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self, AsciiError> {
        let valid = AsciiStr::<C, Rest>::try_from_bytes(bytes)?;
        Ok(Self::from(valid))
    }

    /// Consumes this [`AsciiString`] and returns the underlying [`String`] without reallocating.
    #[inline]
    pub fn into_string(self) -> String {
        self.s
    }

    /// Consumes this [`AsciiString`] and returns the underlying [`Vec<u8>`] without reallocating.
    #[inline]
    pub fn into_bytes(self) -> Vec<u8> {
        self.s.into_bytes()
    }

    /// Converts this [`AsciiString`] into a [`Box<str>`].
    #[inline]
    pub fn into_boxed_str(self) -> Box<str> {
        self.s.into_boxed_str()
    }

    /// Widens this [`AsciiString<C, Rest>`] into an unrestricted `AsciiString<AsciiChar, AsciiChar>`
    /// without reallocating.
    #[inline]
    pub fn into_ascii(self) -> AsciiString<AsciiChar, AsciiChar> {
        AsciiString {
            s: self.s,
            first: PhantomData,
            rest: PhantomData,
        }
    }

    /// Borrows this string as a validated [`AsciiStr<'_, C, Rest>`].
    #[inline]
    pub const fn as_ascii_str(&self) -> AsciiStr<'_, C, Rest> {
        AsciiStr {
            s: self.s.as_str(),
            first: PhantomData,
            rest: PhantomData,
        }
    }

    /// Views the underlying UTF-8 `&str`.
    #[inline]
    pub const fn as_str(&self) -> &str {
        self.s.as_str()
    }

    /// Views the underlying ASCII byte slice `&[u8]`.
    #[inline]
    pub const fn as_bytes(&self) -> &[u8] {
        self.s.as_bytes()
    }

    /// Returns the length of this string in bytes (and ASCII characters).
    #[inline]
    pub const fn len(&self) -> usize {
        self.s.len()
    }

    /// Returns `true` if this string has a length of zero.
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.s.is_empty()
    }

    /// Returns this string's capacity in bytes.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.s.capacity()
    }

    /// Reserves capacity for at least `additional` more bytes.
    #[inline]
    pub fn reserve(&mut self, additional: usize) {
        self.s.reserve(additional);
    }

    /// Reserves exact capacity for `additional` more bytes.
    #[inline]
    pub fn reserve_exact(&mut self, additional: usize) {
        self.s.reserve_exact(additional);
    }

    /// Fallibly reserves capacity for at least `additional` more bytes.
    #[inline]
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.s.try_reserve(additional)
    }

    /// Fallibly reserves exact capacity for `additional` more bytes.
    #[inline]
    pub fn try_reserve_exact(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.s.try_reserve_exact(additional)
    }

    /// Shrinks the capacity of this string to match its length.
    #[inline]
    pub fn shrink_to_fit(&mut self) {
        self.s.shrink_to_fit();
    }

    /// Shrinks the capacity of this string with a lower bound of `min_capacity`.
    #[inline]
    pub fn shrink_to(&mut self, min_capacity: usize) {
        self.s.shrink_to(min_capacity);
    }

    /// Truncates this string to zero length, preserving allocated capacity.
    #[inline]
    pub fn clear(&mut self) {
        self.s.clear();
    }

    /// Returns the leading character typed as `C`, or `None` if empty.
    #[inline]
    pub fn first(&self) -> Option<C> {
        self.as_ascii_str().first()
    }

    /// Replaces the leading character with `ch` in place without reallocating, returning the
    /// previous leading character, or `None` if empty.
    #[inline]
    pub fn set_first(&mut self, ch: C) -> Option<C> {
        let prev = self.first()?;
        let buf = [ch.as_byte()];
        let repl = core::str::from_utf8(&buf).unwrap_or_else(|_| unreachable!());
        self.s.replace_range(0..1, repl);
        Some(prev)
    }

    /// Returns the character at `index` as an unrestricted [`AsciiChar`], or `None` if out of
    /// bounds.
    #[inline]
    pub const fn get_ascii(&self, index: usize) -> Option<AsciiChar> {
        self.as_ascii_str().get_ascii(index)
    }

    /// Returns an iterator yielding each character as an unrestricted [`AsciiChar`].
    #[inline]
    pub fn ascii_chars(&self) -> AsciiChars<'_, AsciiChar> {
        self.as_ascii_str().ascii_chars()
    }

    /// Removes and returns the last character as [`AsciiChar`], or `None` if empty.
    ///
    /// Removing from the end of `<C, Rest>` never changes index `0` unless the string becomes
    /// empty, so this operation is always infallible.
    #[inline]
    pub fn pop_ascii(&mut self) -> Option<AsciiChar> {
        self.s
            .pop()
            .map(|ch| AsciiChar::from_char(ch).unwrap_or_else(|_| unreachable!()))
    }

    /// Appends `ch` if it satisfies `C` (when empty) or `Rest` (when non-empty).
    #[inline]
    pub fn try_push(&mut self, ch: char) -> Result<(), InvalidAsciiChar> {
        if self.is_empty() {
            C::try_from(ch)?;
        } else {
            Rest::try_from(ch)?;
        }
        self.s.push(ch);
        Ok(())
    }

    /// Appends `s` if appending preserves `<C, Rest>`.
    ///
    /// On error, `self` is left unmodified and `AsciiError::pos` is relative to `s`.
    #[inline]
    pub fn try_push_str(&mut self, s: &str) -> Result<(), AsciiError> {
        if s.is_empty() {
            return Ok(());
        }
        if self.is_empty() {
            validate_str::<C, Rest>(s)?;
        } else {
            validate_str::<Rest, Rest>(s)?;
        }
        self.s.push_str(s);
        Ok(())
    }

    /// Inserts `ch` at byte `index` if the resulting string still satisfies `<C, Rest>`.
    ///
    /// # Panics
    ///
    /// Panics if `index > self.len()`.
    #[inline]
    pub fn try_insert(&mut self, index: usize, ch: char) -> Result<(), AsciiError> {
        assert!(
            index <= self.len(),
            "insertion index (is {index}) should be <= len (is {})",
            self.len()
        );
        if index == 0 {
            C::try_from(ch).map_err(|cause| AsciiError { pos: 0, cause })?;
            if let Some(&old_first) = self.s.as_bytes().first()
                && !Rest::contains(old_first)
            {
                let displaced = AsciiChar::from_byte(old_first).unwrap_or_else(|_| unreachable!());
                return Err(AsciiError {
                    pos: 1,
                    cause: InvalidAsciiChar::Disallowed {
                        ch: displaced,
                        charset: Rest::CHARSET_NAME,
                    },
                });
            }
        } else {
            Rest::try_from(ch).map_err(|cause| AsciiError { pos: index, cause })?;
        }
        self.s.insert(index, ch);
        Ok(())
    }

    /// Removes and returns the character at `index` if the remaining string still satisfies
    /// `<C, Rest>`.
    ///
    /// When `index == 0` and `self.len() >= 2`, removal fails with `pos: 0` if the new leading
    /// character (`self[1]`) does not belong to `C`, leaving `self` unchanged.
    ///
    /// # Panics
    ///
    /// Panics if `index >= self.len()`.
    #[inline]
    pub fn try_remove(&mut self, index: usize) -> Result<AsciiChar, AsciiError> {
        assert!(
            index < self.len(),
            "removal index (is {index}) should be < len (is {})",
            self.len()
        );
        if index == 0
            && let Some(&next) = self.s.as_bytes().get(1)
            && !C::contains(next)
        {
            let ch = AsciiChar::from_byte(next).unwrap_or_else(|_| unreachable!());
            return Err(AsciiError {
                pos: 0,
                cause: InvalidAsciiChar::Disallowed {
                    ch,
                    charset: C::CHARSET_NAME,
                },
            });
        }
        let removed = self.s.remove(index);
        Ok(AsciiChar::from_char(removed).unwrap_or_else(|_| unreachable!()))
    }
}

impl<C: AsciiCharset> AsciiString<C, C> {
    /// Returns the character at `index` typed as `C`, or `None` if out of bounds.
    #[inline]
    pub fn get(&self, index: usize) -> Option<C> {
        self.as_ascii_str().get(index)
    }

    /// Returns the last character typed as `C`, or `None` if empty.
    #[inline]
    pub fn last(&self) -> Option<C> {
        self.as_ascii_str().last()
    }

    /// Returns an iterator yielding each character typed as `C`.
    #[inline]
    pub fn chars(&self) -> AsciiChars<'_, C> {
        self.as_ascii_str().chars()
    }

    /// Appends `ch` to the end of this homogeneous [`AsciiString<C>`].
    #[inline]
    pub fn push(&mut self, ch: C) {
        self.s.push(ch.as_char());
    }

    /// Appends a homogeneous [`AsciiStr<'_, C>`] slice to the end of this string.
    #[inline]
    pub fn push_ascii_str(&mut self, s: AsciiStr<'_, C, C>) {
        self.s.push_str(s.as_str());
    }

    /// Removes and returns the last character typed as `C`, or `None` if empty.
    #[inline]
    pub fn pop(&mut self) -> Option<C> {
        self.s.pop().and_then(|ch| C::try_from(ch).ok())
    }

    /// Inserts `ch` at byte `index`.
    ///
    /// # Panics
    ///
    /// Panics if `index > self.len()`.
    #[inline]
    pub fn insert(&mut self, index: usize, ch: C) {
        self.s.insert(index, ch.as_char());
    }

    /// Removes and returns the character at `index` typed as `C`.
    ///
    /// # Panics
    ///
    /// Panics if `index >= self.len()`.
    #[inline]
    pub fn remove(&mut self, index: usize) -> C {
        let removed = self.s.remove(index);
        C::try_from(removed).unwrap_or_else(|_| unreachable!())
    }

    /// Replaces the character at `index` with `ch` in place without reallocating, returning the
    /// previous character.
    ///
    /// # Panics
    ///
    /// Panics if `index >= self.len()`.
    #[inline]
    pub fn set(&mut self, index: usize, ch: C) -> C {
        let prev = self.get(index).expect("index out of bounds");
        let buf = [ch.as_byte()];
        let repl = core::str::from_utf8(&buf).unwrap_or_else(|_| unreachable!());
        self.s.replace_range(index..index + 1, repl);
        prev
    }
}

impl<C: AsciiCharset> FromIterator<C> for AsciiString<C, C> {
    fn from_iter<T: IntoIterator<Item = C>>(iter: T) -> Self {
        let iter = iter.into_iter();
        let (lower, _) = iter.size_hint();
        let mut out = Self::with_capacity(lower);
        for ch in iter {
            out.push(ch);
        }
        out
    }
}

impl<C: AsciiCharset> Extend<C> for AsciiString<C, C> {
    fn extend<T: IntoIterator<Item = C>>(&mut self, iter: T) {
        let iter = iter.into_iter();
        let (lower, _) = iter.size_hint();
        self.reserve(lower);
        for ch in iter {
            self.push(ch);
        }
    }
}

impl<'a, C: AsciiCharset> Extend<AsciiStr<'a, C, C>> for AsciiString<C, C> {
    fn extend<T: IntoIterator<Item = AsciiStr<'a, C, C>>>(&mut self, iter: T) {
        for slice in iter {
            self.push_ascii_str(slice);
        }
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> Deref for AsciiString<C, Rest> {
    type Target = str;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.s.as_str()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> AsRef<str> for AsciiString<C, Rest> {
    #[inline]
    fn as_ref(&self) -> &str {
        self.s.as_str()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> AsRef<[u8]> for AsciiString<C, Rest> {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.s.as_bytes()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> Borrow<str> for AsciiString<C, Rest> {
    #[inline]
    fn borrow(&self) -> &str {
        self.s.as_str()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> fmt::Display for AsciiString<C, Rest> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.s)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> fmt::Debug for AsciiString<C, Rest> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.s, f)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> FromStr for AsciiString<C, Rest> {
    type Err = AsciiError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from_str(s)
    }
}

// === Conversions to/from AsciiStr and standard stringly / byte buffers ===

impl<C: AsciiCharset, Rest: AsciiCharset> From<AsciiStr<'_, C, Rest>> for AsciiString<C, Rest> {
    #[inline]
    fn from(value: AsciiStr<'_, C, Rest>) -> Self {
        Self {
            s: String::from(value.as_str()),
            first: PhantomData,
            rest: PhantomData,
        }
    }
}

impl<'a, C: AsciiCharset, Rest: AsciiCharset> From<&'a AsciiString<C, Rest>>
    for AsciiStr<'a, C, Rest>
{
    #[inline]
    fn from(value: &'a AsciiString<C, Rest>) -> Self {
        value.as_ascii_str()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> TryFrom<&str> for AsciiString<C, Rest> {
    type Error = AsciiError;

    #[inline]
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::try_from_str(value)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> TryFrom<&[u8]> for AsciiString<C, Rest> {
    type Error = AsciiError;

    #[inline]
    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Self::try_from_bytes(value)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> TryFrom<String> for AsciiString<C, Rest> {
    type Error = FromAsciiError<String>;

    #[inline]
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::from_string(value)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> TryFrom<Vec<u8>> for AsciiString<C, Rest> {
    type Error = FromAsciiError<Vec<u8>>;

    #[inline]
    fn try_from(value: Vec<u8>) -> Result<Self, Self::Error> {
        Self::from_utf8(value)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> TryFrom<Box<str>> for AsciiString<C, Rest> {
    type Error = AsciiError;

    #[inline]
    fn try_from(value: Box<str>) -> Result<Self, Self::Error> {
        Self::from_string(String::from(value)).map_err(AsciiError::from)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> TryFrom<Cow<'_, str>> for AsciiString<C, Rest> {
    type Error = AsciiError;

    #[inline]
    fn try_from(value: Cow<'_, str>) -> Result<Self, Self::Error> {
        match value {
            Cow::Borrowed(s) => Self::try_from_str(s),
            Cow::Owned(s) => Self::from_string(s).map_err(AsciiError::from),
        }
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> TryFrom<Rc<str>> for AsciiString<C, Rest> {
    type Error = AsciiError;

    #[inline]
    fn try_from(value: Rc<str>) -> Result<Self, Self::Error> {
        Self::try_from_str(&value)
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<C: AsciiCharset, Rest: AsciiCharset> TryFrom<Arc<str>> for AsciiString<C, Rest> {
    type Error = AsciiError;

    #[inline]
    fn try_from(value: Arc<str>) -> Result<Self, Self::Error> {
        Self::try_from_str(&value)
    }
}

#[cfg(feature = "serde")]
impl<C: AsciiCharset, Rest: AsciiCharset> TryFrom<serde_str_helpers::DeserBorrowStr<'_>>
    for AsciiString<C, Rest>
{
    type Error = AsciiError;

    #[inline]
    fn try_from(value: serde_str_helpers::DeserBorrowStr<'_>) -> Result<Self, Self::Error> {
        Self::try_from(Cow::from(value))
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> From<AsciiString<C, Rest>> for String {
    #[inline]
    fn from(value: AsciiString<C, Rest>) -> Self {
        value.s
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> From<AsciiString<C, Rest>> for Vec<u8> {
    #[inline]
    fn from(value: AsciiString<C, Rest>) -> Self {
        value.s.into_bytes()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> From<AsciiString<C, Rest>> for Box<str> {
    #[inline]
    fn from(value: AsciiString<C, Rest>) -> Self {
        value.s.into_boxed_str()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> From<AsciiString<C, Rest>> for Cow<'_, str> {
    #[inline]
    fn from(value: AsciiString<C, Rest>) -> Self {
        Cow::Owned(value.s)
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> From<AsciiString<C, Rest>> for Rc<str> {
    #[inline]
    fn from(value: AsciiString<C, Rest>) -> Self {
        Rc::from(value.s)
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<C: AsciiCharset, Rest: AsciiCharset> From<AsciiString<C, Rest>> for Arc<str> {
    #[inline]
    fn from(value: AsciiString<C, Rest>) -> Self {
        Arc::from(value.s)
    }
}

#[cfg(feature = "serde")]
impl<C: AsciiCharset, Rest: AsciiCharset> From<AsciiString<C, Rest>>
    for serde_str_helpers::DeserBorrowStr<'_>
{
    #[inline]
    fn from(value: AsciiString<C, Rest>) -> Self {
        serde_str_helpers::DeserBorrowStr::from(value.s)
    }
}

// === Cross-type PartialEq ===

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<str> for AsciiString<C, Rest> {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        self.s == other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<&str> for AsciiString<C, Rest> {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.s == *other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<AsciiString<C, Rest>> for str {
    #[inline]
    fn eq(&self, other: &AsciiString<C, Rest>) -> bool {
        self == other.s
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<AsciiString<C, Rest>> for &str {
    #[inline]
    fn eq(&self, other: &AsciiString<C, Rest>) -> bool {
        *self == other.s
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<String> for AsciiString<C, Rest> {
    #[inline]
    fn eq(&self, other: &String) -> bool {
        self.s == *other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<AsciiString<C, Rest>> for String {
    #[inline]
    fn eq(&self, other: &AsciiString<C, Rest>) -> bool {
        *self == other.s
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<Cow<'_, str>> for AsciiString<C, Rest> {
    #[inline]
    fn eq(&self, other: &Cow<'_, str>) -> bool {
        self.s == *other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<AsciiStr<'_, C, Rest>>
    for AsciiString<C, Rest>
{
    #[inline]
    fn eq(&self, other: &AsciiStr<'_, C, Rest>) -> bool {
        self.s == other.as_str()
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<AsciiString<C, Rest>>
    for AsciiStr<'_, C, Rest>
{
    #[inline]
    fn eq(&self, other: &AsciiString<C, Rest>) -> bool {
        self.as_str() == other.s
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<[u8]> for AsciiString<C, Rest> {
    #[inline]
    fn eq(&self, other: &[u8]) -> bool {
        self.s.as_bytes() == other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<&[u8]> for AsciiString<C, Rest> {
    #[inline]
    fn eq(&self, other: &&[u8]) -> bool {
        self.s.as_bytes() == *other
    }
}

impl<C: AsciiCharset, Rest: AsciiCharset> PartialEq<Vec<u8>> for AsciiString<C, Rest> {
    #[inline]
    fn eq(&self, other: &Vec<u8>) -> bool {
        self.s.as_bytes() == other.as_slice()
    }
}

#[cfg(feature = "serde")]
impl<C: AsciiCharset, Rest: AsciiCharset> serde_core::Serialize for AsciiString<C, Rest> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde_core::Serializer,
    {
        serializer.serialize_str(&self.s)
    }
}

#[cfg(feature = "serde")]
impl<'de, C: AsciiCharset, Rest: AsciiCharset> serde_core::Deserialize<'de>
    for AsciiString<C, Rest>
{
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde_core::Deserializer<'de>,
    {
        let s = serde_str_helpers::DeserBorrowStr::deserialize(deserializer)?;
        Self::try_from(s).map_err(serde_core::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::charset::{
        AlphaLower, AlphaNum, AlphaNumUnderscore, AlphaUnderscore, AlphaUpper, AsciiPrintable,
        HexLower,
    };
    use crate::{ascii, astr};

    #[test]
    fn zero_reallocation_conversions_and_set() {
        let orig = String::from("deadbeef");
        let ptr = orig.as_ptr();

        let mut hex: AsciiString<HexLower> = AsciiString::from_string(orig).unwrap();
        assert_eq!(hex.as_ptr(), ptr);

        // In-place `set` preserves buffer allocation.
        let prev = hex.set(0, HexLower::Zero);
        assert_eq!(prev, HexLower::d);
        assert_eq!(hex, "0eadbeef");
        assert_eq!(hex.as_ptr(), ptr);

        // Widening to unrestricted AsciiString preserves buffer allocation.
        let wide: AsciiString = hex.into_ascii();
        assert_eq!(wide.as_ptr(), ptr);

        // Extracting String and Vec<u8> preserves buffer allocation.
        let back_str: String = wide.into_string();
        assert_eq!(back_str.as_ptr(), ptr);

        let raw = back_str.into_bytes();
        let raw_ptr = raw.as_ptr();
        let from_vec: AsciiString<HexLower> = AsciiString::from_utf8(raw).unwrap();
        assert_eq!(from_vec.as_ptr(), raw_ptr);

        // Error recovery returns exact original buffer without reallocation.
        let bad = String::from("DEAD");
        let bad_ptr = bad.as_ptr();
        let err = AsciiString::<HexLower>::from_string(bad).unwrap_err();
        assert_eq!(err.ascii_error().pos, 0);
        let recovered = err.into_source();
        assert_eq!(recovered.as_ptr(), bad_ptr);
    }

    #[test]
    fn homogeneous_mutations_and_iterators() {
        let mut s: AsciiString<HexLower> = ascii!("ab", HexLower);
        s.push(HexLower::Zero);
        s.insert(1, HexLower::f);
        assert_eq!(s, "af0b".replace("0b", "b0")); // "afb0"
        assert_eq!(s.as_str(), "afb0");
        assert_eq!(s.remove(1), HexLower::f);
        assert_eq!(s, "ab0");
        assert_eq!(s.pop(), Some(HexLower::Zero));
        assert_eq!(s, "ab");

        let collected: AsciiString<HexLower> = [HexLower::c, HexLower::a, HexLower::f, HexLower::e]
            .into_iter()
            .collect();
        assert_eq!(collected, "cafe");
        s.extend([HexLower::One, HexLower::Two]);
        s.push_ascii_str(astr!("34", HexLower));
        assert_eq!(s, "ab1234");
    }

    #[test]
    fn heterogeneous_mutations_and_leading_char_invariants() {
        let mut ident: AsciiString<AlphaUpper, AlphaNum> = ascii!("A1b", AlphaUpper, AlphaNum);
        assert_eq!(ident.first(), Some(AlphaUpper::A));
        assert_eq!(ident.set_first(AlphaUpper::Z), Some(AlphaUpper::A));
        assert_eq!(ident, "Z1b");
        assert_eq!(ident.set_first(AlphaUpper::A), Some(AlphaUpper::Z));
        assert_eq!(ident, "A1b");

        // Removing index 0 when index 1 ('1') is disallowed in `AlphaUpper` fails and leaves "A1b" intact.
        assert_eq!(
            ident.try_remove(0),
            Err(AsciiError {
                pos: 0,
                cause: InvalidAsciiChar::Disallowed {
                    ch: AsciiChar::One,
                    charset: "AlphaUpper",
                },
            })
        );
        assert_eq!(ident, "A1b");

        // Removing index 1 ('1') succeeds, after which removing index 0 ('A') fails because 'b' is lowercase!
        assert_eq!(ident.try_remove(1), Ok(AsciiChar::One));
        assert_eq!(ident, "Ab");
        assert!(ident.try_remove(0).is_err());

        // Appending uppercase and removing index 0 when index 1 IS uppercase succeeds.
        ident.try_push('Z').unwrap();
        assert_eq!(ident.try_remove(1), Ok(AsciiChar::b));
        assert_eq!(ident, "AZ");
        assert_eq!(ident.try_remove(0), Ok(AsciiChar::A));
        assert_eq!(ident, "Z");

        // `pop_ascii` on single-element string yields empty "".
        assert_eq!(ident.pop_ascii(), Some(AsciiChar::Z));
        assert!(ident.is_empty());

        // `try_push` and `try_push_str` enforce `C` when empty and `Rest` when non-empty.
        assert!(ident.try_push('1').is_err());
        assert!(ident.try_push_str("123").is_err());
        ident.try_push('B').unwrap();
        ident.try_push_str("123").unwrap();
        assert_eq!(ident, "B123");

        // Disjoint `<AlphaUpper, AlphaLower>` rejects `try_insert(0, 'B')` because old `'A'` shifts to index 1!
        let mut disjoint: AsciiString<AlphaUpper, AlphaLower> =
            AsciiString::try_from_str("Abc").unwrap();
        assert_eq!(
            disjoint.try_insert(0, 'B'),
            Err(AsciiError {
                pos: 1,
                cause: InvalidAsciiChar::Disallowed {
                    ch: AsciiChar::A,
                    charset: "AlphaLower",
                },
            })
        );
        assert_eq!(disjoint, "Abc");
        disjoint.try_insert(1, 'z').unwrap();
        assert_eq!(disjoint, "Azbc");
    }

    #[test]
    fn stringly_conversions_and_control_chars() {
        // Control chars allowed in AsciiString, rejected in AsciiString<AsciiPrintable>.
        let ctrl: AsciiString = AsciiString::try_from_str("hi\n\0\x7F").unwrap();
        assert_eq!(ctrl.len(), 5);
        assert!(AsciiString::<AsciiPrintable>::try_from_str("hi\n").is_err());

        let boxed: Box<str> = Box::from("foo_1");
        let s = AsciiString::<AlphaUnderscore, AlphaNumUnderscore>::try_from(boxed).unwrap();
        let rc: Rc<str> = Rc::from(s.clone());
        #[cfg(target_has_atomic = "ptr")]
        {
            let arc: Arc<str> = Arc::from(s.clone());
            assert_eq!(
                AsciiString::<AlphaUnderscore, AlphaNumUnderscore>::try_from(arc).unwrap(),
                "foo_1"
            );
        }
        let cow: Cow<'_, str> = Cow::from(s);
        assert_eq!(
            AsciiString::<AlphaUnderscore, AlphaNumUnderscore>::try_from(rc).unwrap(),
            "foo_1"
        );
        assert_eq!(
            AsciiString::<AlphaUnderscore, AlphaNumUnderscore>::try_from(cow).unwrap(),
            "foo_1"
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_json_roundtrip_and_escaped() {
        let val: AsciiString<HexLower> = ascii!("deadbeef", HexLower);
        let json = serde_json::to_string(&val).unwrap();
        assert_eq!(json, "\"deadbeef\"");

        let parsed: AsciiString<HexLower> = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, val);

        // Escaped JSON string exercises `DeserBorrowStr` owned unescaping path.
        let escaped: AsciiString = serde_json::from_str(r#""line1\nline2""#).unwrap();
        assert_eq!(escaped, "line1\nline2");

        // Invalid subset fails cleanly during deserialization.
        assert!(serde_json::from_str::<AsciiString<HexLower>>("\"DEADBEEF\"").is_err());
        assert!(serde_json::from_str::<AsciiString<AsciiPrintable>>(r#""line1\nline2""#).is_err());
    }
}
