// Rust language amplification library providing multiple generic trait
// implementations, type wrappers, derive macros and other language enhancements
//
// Written in 2019-2020 by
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

//! Helpers for using `serde` with stringly values while minimizing heap allocations.
//!
//! This crate is `#![no_std]`. By default, the `alloc` feature is enabled so escaped or
//! buffered strings can fall back to an owned allocation (`Cow::Owned`). Disabling default
//! features allows purely zero-copy borrowing (`&'de str`) in allocator-free environments.
//!
//! ## Overview
//!
//! - [`DeserBorrowStr`]: Wrapper around `Cow<'a, str>` (or `&'a str` without `alloc`) for use
//!   with `#[serde(try_from = "DeserBorrowStr")]`, borrowing directly from the input whenever
//!   possible.
//! - [`serialize`] and [`deserialize`]: Helpers usable with `#[serde(with = "serde_str_helpers")]`
//!   for any type implementing [`Display`](core::fmt::Display) and [`FromStr`].

#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(feature = "alloc")]
use alloc::borrow::{Cow, ToOwned};
#[cfg(feature = "alloc")]
use alloc::boxed::Box;
#[cfg(feature = "alloc")]
use alloc::string::String;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;
use core::borrow::Borrow;
use core::fmt;
use core::ops::Deref;
use core::str::{self, FromStr};

use serde_core::de::{self, Deserialize, Deserializer, Unexpected, Visitor};
use serde_core::ser::{Serialize, Serializer};

#[cfg(feature = "alloc")]
type Inner<'a> = Cow<'a, str>;
#[cfg(not(feature = "alloc"))]
type Inner<'a> = &'a str;

/// A helper for deserializing stringly types via `TryFrom` without unnecessary allocations.
///
/// When using `#[serde(try_from = "String")]` to deserialize a value that does not need to own
/// a `String` (such as an integer or identifier), `serde` always allocates a `String` even when
/// the input buffer already contains an unescaped UTF-8 slice.
///
/// Using `alloc::borrow::Cow<'de, str>` directly does not avoid that allocation because its
/// default `Deserialize` implementation does not borrow from the deserializer. `DeserBorrowStr`
/// borrows the `&str` whenever possible and, when the `alloc` feature is enabled, only allocates
/// if string decoding (such as unescaping) is required.
///
/// ## Example
///
/// ```
/// use serde::Deserialize;
/// use serde_str_helpers::DeserBorrowStr;
///
/// #[derive(Deserialize)]
/// #[serde(try_from = "DeserBorrowStr")]
/// struct StringlyNumber(u64);
///
/// impl TryFrom<DeserBorrowStr<'_>> for StringlyNumber {
///     type Error = core::num::ParseIntError;
///
///     fn try_from(value: DeserBorrowStr<'_>) -> Result<Self, Self::Error> {
///         value.parse().map(StringlyNumber)
///     }
/// }
///
/// let x: StringlyNumber = serde_json::from_str("\"42\"").expect("Failed to deserialize");
/// assert_eq!(x.0, 42);
/// ```
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct DeserBorrowStr<'a>(Inner<'a>);

impl DeserBorrowStr<'_> {
    /// Extracts a string slice containing the entire `DeserBorrowStr`.
    #[inline]
    pub fn as_str(&self) -> &str {
        #[cfg(feature = "alloc")]
        {
            &self.0
        }
        #[cfg(not(feature = "alloc"))]
        {
            self.0
        }
    }

    /// Returns `true` if the underlying string is borrowed rather than heap-allocated.
    #[cfg(feature = "alloc")]
    #[inline]
    pub fn is_borrowed(&self) -> bool {
        matches!(self.0, Cow::Borrowed(_))
    }
}

impl<'a> From<&'a str> for DeserBorrowStr<'a> {
    #[inline]
    fn from(value: &'a str) -> Self {
        #[cfg(feature = "alloc")]
        {
            DeserBorrowStr(Cow::Borrowed(value))
        }
        #[cfg(not(feature = "alloc"))]
        {
            DeserBorrowStr(value)
        }
    }
}

#[cfg(feature = "alloc")]
impl<'a> From<Cow<'a, str>> for DeserBorrowStr<'a> {
    #[inline]
    fn from(value: Cow<'a, str>) -> Self {
        DeserBorrowStr(value)
    }
}

#[cfg(feature = "alloc")]
impl From<String> for DeserBorrowStr<'_> {
    #[inline]
    fn from(value: String) -> Self {
        DeserBorrowStr(Cow::Owned(value))
    }
}

#[cfg(feature = "alloc")]
impl From<Box<str>> for DeserBorrowStr<'_> {
    #[inline]
    fn from(value: Box<str>) -> Self {
        DeserBorrowStr(Cow::Owned(String::from(value)))
    }
}

#[cfg(feature = "alloc")]
impl<'a> From<DeserBorrowStr<'a>> for Cow<'a, str> {
    #[inline]
    fn from(value: DeserBorrowStr<'a>) -> Self {
        value.0
    }
}

// Useful in cases conversion is conditional (saves allocation if not needed).
#[cfg(feature = "alloc")]
impl From<DeserBorrowStr<'_>> for String {
    #[inline]
    fn from(value: DeserBorrowStr<'_>) -> Self {
        value.0.into_owned()
    }
}

#[cfg(feature = "alloc")]
impl From<DeserBorrowStr<'_>> for Box<str> {
    #[inline]
    fn from(value: DeserBorrowStr<'_>) -> Self {
        value.0.into_owned().into_boxed_str()
    }
}

impl Borrow<str> for DeserBorrowStr<'_> {
    #[inline]
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<str> for DeserBorrowStr<'_> {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl Deref for DeserBorrowStr<'_> {
    type Target = str;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl fmt::Display for DeserBorrowStr<'_> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl PartialEq<str> for DeserBorrowStr<'_> {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<DeserBorrowStr<'_>> for str {
    #[inline]
    fn eq(&self, other: &DeserBorrowStr<'_>) -> bool {
        self == other.as_str()
    }
}

impl PartialEq<&str> for DeserBorrowStr<'_> {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl PartialEq<DeserBorrowStr<'_>> for &str {
    #[inline]
    fn eq(&self, other: &DeserBorrowStr<'_>) -> bool {
        *self == other.as_str()
    }
}

#[cfg(feature = "alloc")]
impl PartialEq<String> for DeserBorrowStr<'_> {
    #[inline]
    fn eq(&self, other: &String) -> bool {
        self.as_str() == other.as_str()
    }
}

#[cfg(feature = "alloc")]
impl PartialEq<DeserBorrowStr<'_>> for String {
    #[inline]
    fn eq(&self, other: &DeserBorrowStr<'_>) -> bool {
        self.as_str() == other.as_str()
    }
}

#[cfg(feature = "alloc")]
impl PartialEq<Cow<'_, str>> for DeserBorrowStr<'_> {
    #[inline]
    fn eq(&self, other: &Cow<'_, str>) -> bool {
        self.as_str() == other.as_ref()
    }
}

#[cfg(feature = "alloc")]
impl PartialEq<DeserBorrowStr<'_>> for Cow<'_, str> {
    #[inline]
    fn eq(&self, other: &DeserBorrowStr<'_>) -> bool {
        self.as_ref() == other.as_str()
    }
}

impl Serialize for DeserBorrowStr<'_> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

struct DeserBorrowStrVisitor;

impl<'de> Visitor<'de> for DeserBorrowStrVisitor {
    type Value = DeserBorrowStr<'de>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        #[cfg(feature = "alloc")]
        {
            formatter.write_str("a string")
        }
        #[cfg(not(feature = "alloc"))]
        {
            formatter.write_str("a borrowed string")
        }
    }

    #[inline]
    fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(DeserBorrowStr::from(v))
    }

    #[cfg(feature = "alloc")]
    #[inline]
    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(DeserBorrowStr(Cow::Owned(v.to_owned())))
    }

    #[cfg(feature = "alloc")]
    #[inline]
    fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(DeserBorrowStr(Cow::Owned(v)))
    }

    #[inline]
    fn visit_borrowed_bytes<E>(self, v: &'de [u8]) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        match str::from_utf8(v) {
            Ok(s) => Ok(DeserBorrowStr::from(s)),
            Err(_) => Err(de::Error::invalid_value(Unexpected::Bytes(v), &self)),
        }
    }

    #[cfg(feature = "alloc")]
    #[inline]
    fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        match str::from_utf8(v) {
            Ok(s) => Ok(DeserBorrowStr(Cow::Owned(s.to_owned()))),
            Err(_) => Err(de::Error::invalid_value(Unexpected::Bytes(v), &self)),
        }
    }

    #[cfg(feature = "alloc")]
    #[inline]
    fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        match String::from_utf8(v) {
            Ok(s) => Ok(DeserBorrowStr(Cow::Owned(s))),
            Err(e) => Err(de::Error::invalid_value(
                Unexpected::Bytes(&e.into_bytes()),
                &self,
            )),
        }
    }
}

impl<'de: 'a, 'a> Deserialize<'de> for DeserBorrowStr<'a> {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_str(DeserBorrowStrVisitor)
    }
}

/// Serializes a value as a string using its [`Display`](fmt::Display) implementation without
/// allocating an intermediate `String`.
///
/// Can be paired with [`deserialize`] via `#[serde(with = "serde_str_helpers")]` or used alone
/// via `#[serde(serialize_with = "serde_str_helpers::serialize")]`.
///
/// ## Example
///
/// ```
/// use serde::{Deserialize, Serialize};
///
/// #[derive(Serialize, Deserialize, PartialEq, Debug)]
/// struct PortConfig {
///     #[serde(with = "serde_str_helpers")]
///     port: u16,
/// }
///
/// let json = serde_json::to_string(&PortConfig { port: 8080 }).unwrap();
/// assert_eq!(json, r#"{"port":"8080"}"#);
///
/// let parsed: PortConfig = serde_json::from_str(&json).unwrap();
/// assert_eq!(parsed, PortConfig { port: 8080 });
/// ```
#[inline]
pub fn serialize<T, S>(value: &T, serializer: S) -> Result<S::Ok, S::Error>
where
    T: ?Sized + fmt::Display,
    S: Serializer,
{
    serializer.collect_str(value)
}

/// Deserializes a value from a string using its [`FromStr`] implementation, borrowing directly
/// from the input buffer whenever possible via [`DeserBorrowStr`].
///
/// Can be paired with [`serialize`] via `#[serde(with = "serde_str_helpers")]` or used alone
/// via `#[serde(deserialize_with = "serde_str_helpers::deserialize")]`.
#[inline]
pub fn deserialize<'de, T, D>(deserializer: D) -> Result<T, D::Error>
where
    T: FromStr,
    T::Err: fmt::Display,
    D: Deserializer<'de>,
{
    let s = DeserBorrowStr::deserialize(deserializer)?;
    T::from_str(&s).map_err(de::Error::custom)
}

#[cfg(test)]
mod tests {
    use super::DeserBorrowStr;
    use core::borrow::Borrow;
    use serde::{Deserialize, Serialize};

    #[test]
    fn actually_borrows_str() {
        #[derive(Deserialize)]
        #[serde(try_from = "DeserBorrowStr")]
        struct CheckDeser;

        impl TryFrom<DeserBorrowStr<'_>> for CheckDeser {
            type Error = &'static str;

            fn try_from(value: DeserBorrowStr<'_>) -> Result<Self, Self::Error> {
                #[cfg(feature = "alloc")]
                if !value.is_borrowed() {
                    return Err("String not borrowed");
                }
                if value != "The Times 03/Jan/2009 Chancellor on brink of second bailout for banks"
                {
                    return Err("Unexpected string content");
                }
                Ok(CheckDeser)
            }
        }

        let _ = serde_json::from_str::<CheckDeser>(
            "\"The Times 03/Jan/2009 Chancellor on brink of second bailout for banks\"",
        )
        .unwrap();
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn unescapes_into_owned_when_needed() {
        let escaped: DeserBorrowStr<'_> = serde_json::from_str(r#""hello\nworld""#).unwrap();
        assert!(!escaped.is_borrowed());
        assert_eq!(escaped, "hello\nworld");
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn conversions_cow() {
        use alloc::borrow::{Cow, ToOwned};

        let before_conversion = Cow::Borrowed("foo");
        let after_conversion = Cow::from(DeserBorrowStr::from(before_conversion.clone()));
        assert_eq!(after_conversion, before_conversion);

        let before_conversion: Cow<'_, str> = Cow::Owned("foo".to_owned());
        let after_conversion = Cow::from(DeserBorrowStr::from(before_conversion.clone()));
        assert_eq!(after_conversion, before_conversion);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn conversions_string_and_box() {
        use alloc::borrow::{Cow, ToOwned};
        use alloc::boxed::Box;
        use alloc::string::String;

        let before_conversion = Cow::Borrowed("foo");
        let after_conversion = String::from(DeserBorrowStr::from(before_conversion.clone()));
        assert_eq!(after_conversion, before_conversion);

        let before_conversion: Cow<'_, str> = Cow::Owned("foo".to_owned());
        let after_conversion = String::from(DeserBorrowStr::from(before_conversion.clone()));
        assert_eq!(after_conversion, before_conversion);

        let from_string = DeserBorrowStr::from(String::from("bar"));
        assert!(!from_string.is_borrowed());
        let boxed = Box::<str>::from(from_string);
        assert_eq!(&*boxed, "bar");
        assert_eq!(DeserBorrowStr::from(boxed), "bar");
    }

    #[test]
    fn conversions_refs_and_traits() {
        let borrowed = DeserBorrowStr::from("foo");
        assert_eq!(borrowed.as_str(), "foo");
        assert_eq!(borrowed.as_ref(), "foo");
        let as_borrow: &str = borrowed.borrow();
        assert_eq!(as_borrow, "foo");
        assert_eq!(borrowed, *"foo");
        assert_eq!("foo", borrowed);

        #[cfg(feature = "alloc")]
        {
            use alloc::borrow::ToOwned;
            let owned = DeserBorrowStr::from("foo".to_owned());
            assert_eq!(owned.as_ref(), "foo");
            let as_borrow: &str = owned.borrow();
            assert_eq!(as_borrow, "foo");
            assert_eq!(borrowed, owned);
            assert_eq!(alloc::format!("{owned}"), "foo");
        }
    }

    #[test]
    fn deref() {
        let string = "This isn't the kind of software where we can leave so many unresolved bugs that we need a tracker for them.";
        let wrapped = DeserBorrowStr::from(string);
        assert_eq!(&*wrapped, string);
    }

    #[test]
    fn serde_with_roundtrip() {
        #[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
        struct Wrapper {
            #[serde(with = "crate")]
            number: u64,
        }

        let val = Wrapper { number: 1337 };
        #[cfg(feature = "alloc")]
        {
            let json = serde_json::to_string(&val).unwrap();
            assert_eq!(json, r#"{"number":"1337"}"#);
            let parsed: Wrapper = serde_json::from_str(&json).unwrap();
            assert_eq!(parsed, val);
        }
        #[cfg(not(feature = "alloc"))]
        {
            let parsed: Wrapper = serde_json::from_str(r#"{"number":"1337"}"#).unwrap();
            assert_eq!(parsed, val);
        }
    }
}
