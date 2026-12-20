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

use core::borrow::Borrow;
use core::fmt;
use core::marker::PhantomData;
use core::ops::Deref;
use core::str::FromStr;

use heapless::{LenType, String};

use crate::{AsciiChar, AsciiCharset, AsciiError, AsciiGraphic, AsciiPrintable, AsciiStr};

/// Validation or capacity failure when constructing a fixed-capacity ASCII string.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum HeaplessAsciiError {
    /// A character does not belong to the requested charset.
    Ascii(AsciiError),
    /// The input exceeds the inline storage capacity.
    Capacity {
        /// Input length in bytes.
        len: usize,
        /// Available bytes.
        capacity: usize,
    },
}

impl fmt::Display for HeaplessAsciiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ascii(e) => e.fmt(f),
            Self::Capacity { len, capacity } => {
                write!(f, "ASCII length {len} exceeds capacity {capacity}")
            }
        }
    }
}

impl core::error::Error for HeaplessAsciiError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Ascii(err) => Some(err),
            Self::Capacity { .. } => None,
        }
    }
}

/// Owned ASCII string storing up to `CAP` bytes inline with length type `L`.
/// The first character must belong to `C` and subsequent characters to `Rest`.
/// Like [`AsciiStr`], the empty string is valid for any charset.
///
/// ```
/// use amplify_ascii::{Alpha, AlphaNum, HeaplessAscii};
/// type Tag = HeaplessAscii<8, Alpha, AlphaNum, u8>;
/// let tag = Tag::try_from_str("A123").unwrap();
/// assert_eq!(tag.as_str(), "A123");
/// assert!(Tag::try_from_str("123").is_err());
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct HeaplessAscii<
    const CAP: usize,
    C: AsciiCharset = AsciiChar,
    Rest: AsciiCharset = C,
    L: LenType = usize,
> {
    s: String<CAP, L>,
    charset: PhantomData<(C, Rest)>,
}

impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> HeaplessAscii<CAP, C, R, L> {
    /// Creates an empty string.
    pub const fn new() -> Self {
        Self {
            s: String::new(),
            charset: PhantomData,
        }
    }

    /// Copies a validated slice into inline storage.
    pub fn try_from_ascii_str(s: AsciiStr<'_, C, R>) -> Result<Self, HeaplessAsciiError> {
        let bytes = String::try_from(s.as_str()).map_err(|_| HeaplessAsciiError::Capacity {
            len: s.len(),
            capacity: CAP,
        })?;
        Ok(Self {
            s: bytes,
            charset: PhantomData,
        })
    }

    /// Validates UTF-8 input, reporting invalid Unicode characters by byte offset.
    pub fn try_from_str(s: &str) -> Result<Self, HeaplessAsciiError> {
        Self::try_from_ascii_str(AsciiStr::try_from_str(s).map_err(HeaplessAsciiError::Ascii)?)
    }

    /// Validates raw bytes, reporting invalid bytes by offset.
    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self, HeaplessAsciiError> {
        Self::try_from_ascii_str(
            AsciiStr::try_from_bytes(bytes).map_err(HeaplessAsciiError::Ascii)?,
        )
    }

    /// Borrows the validated contents without scanning the bytes again.
    pub fn as_ascii_str(&self) -> AsciiStr<'_, C, R> {
        AsciiStr {
            s: self.as_str(),
            first: PhantomData,
            rest: PhantomData,
        }
    }

    /// Borrows the string as UTF-8.
    pub fn as_str(&self) -> &str {
        self.s.as_str()
    }

    /// Returns the number of bytes the inline buffer can hold.
    pub const fn capacity(&self) -> usize {
        CAP
    }

    /// Removes all characters.
    pub fn clear(&mut self) {
        self.s.clear();
    }
}

impl<const CAP: usize, L: LenType> HeaplessAscii<CAP, AsciiGraphic, AsciiGraphic, L> {
    /// Widens graphic ASCII to printable ASCII without revalidation.
    pub fn as_printable_str(&self) -> AsciiStr<'_, AsciiPrintable> {
        AsciiStr {
            s: self.as_str(),
            first: PhantomData,
            rest: PhantomData,
        }
    }
}

impl<const CAP: usize, C: AsciiCharset, L: LenType> HeaplessAscii<CAP, C, C, L> {
    /// Appends a character or returns the character unchanged if the buffer is full.
    pub fn try_push(&mut self, ch: C) -> Result<(), C> {
        self.s.push(ch.as_char()).map_err(|_| ch)
    }
}

impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> Default
    for HeaplessAscii<CAP, C, R, L>
{
    fn default() -> Self {
        Self::new()
    }
}

impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> Deref
    for HeaplessAscii<CAP, C, R, L>
{
    type Target = str;
    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> Borrow<str>
    for HeaplessAscii<CAP, C, R, L>
{
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> AsRef<str>
    for HeaplessAscii<CAP, C, R, L>
{
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> AsRef<[u8]>
    for HeaplessAscii<CAP, C, R, L>
{
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> fmt::Display
    for HeaplessAscii<CAP, C, R, L>
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> FromStr
    for HeaplessAscii<CAP, C, R, L>
{
    type Err = HeaplessAsciiError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from_str(s)
    }
}

impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> TryFrom<&str>
    for HeaplessAscii<CAP, C, R, L>
{
    type Error = HeaplessAsciiError;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::try_from_str(value)
    }
}

impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> TryFrom<&[u8]>
    for HeaplessAscii<CAP, C, R, L>
{
    type Error = HeaplessAsciiError;
    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Self::try_from_bytes(value)
    }
}

impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> TryFrom<AsciiStr<'_, C, R>>
    for HeaplessAscii<CAP, C, R, L>
{
    type Error = HeaplessAsciiError;
    fn try_from(value: AsciiStr<'_, C, R>) -> Result<Self, Self::Error> {
        Self::try_from_ascii_str(value)
    }
}

#[cfg(feature = "serde")]
mod serde {
    use super::*;
    use serde_core::{
        Deserialize, Deserializer, Serialize, Serializer,
        de::{Error, Visitor},
    };

    impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> Serialize
        for HeaplessAscii<CAP, C, R, L>
    {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            s.serialize_str(self.as_str())
        }
    }

    struct AsciiVisitor<T>(PhantomData<T>);

    impl<const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> Visitor<'_>
        for AsciiVisitor<HeaplessAscii<CAP, C, R, L>>
    {
        type Value = HeaplessAscii<CAP, C, R, L>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "an ASCII string of at most {CAP} bytes")
        }
        fn visit_str<E: Error>(self, v: &str) -> Result<Self::Value, E> {
            Self::Value::try_from_str(v).map_err(E::custom)
        }
        fn visit_bytes<E: Error>(self, v: &[u8]) -> Result<Self::Value, E> {
            Self::Value::try_from_bytes(v).map_err(E::custom)
        }
    }

    impl<'de, const CAP: usize, C: AsciiCharset, R: AsciiCharset, L: LenType> Deserialize<'de>
        for HeaplessAscii<CAP, C, R, L>
    {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            d.deserialize_str(AsciiVisitor::<Self>(PhantomData))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Alpha, AlphaNum, InvalidAsciiChar, astr};

    #[test]
    fn leading_and_trailing_sets_and_error_offsets() {
        type Tag = HeaplessAscii<3, Alpha, AlphaNum, u8>;
        let value = Tag::try_from(astr!("A12", Alpha, AlphaNum)).unwrap();
        assert_eq!(value.as_ascii_str().first(), Some(Alpha::A));
        assert_eq!(value.as_str(), "A12");
        assert!(Tag::try_from("1A").is_err());
        assert!(Tag::try_from("A-").is_err());
        assert_eq!(
            Tag::try_from("Axé"),
            Err(HeaplessAsciiError::Ascii(AsciiError {
                pos: 2,
                cause: InvalidAsciiChar::NonAsciiChar('é'),
            }))
        );
        assert_eq!(
            Tag::try_from_bytes(b"A\xff"),
            Err(HeaplessAsciiError::Ascii(AsciiError {
                pos: 1,
                cause: InvalidAsciiChar::NonAsciiByte(255),
            }))
        );
        assert_eq!(
            Tag::try_from("A123"),
            Err(HeaplessAsciiError::Capacity {
                len: 4,
                capacity: 3
            })
        );
    }

    #[test]
    fn graphic_excludes_only_space_from_printable() {
        for byte in 0..=255 {
            assert_eq!(AsciiGraphic::contains(byte), byte.is_ascii_graphic());
            if let Ok(ch) = AsciiGraphic::from_byte(byte) {
                assert_eq!(ch.to_printable().as_byte(), byte);
            }
        }
        let mut s = HeaplessAscii::<1, AsciiGraphic>::new();
        s.try_push(AsciiGraphic::Tilde).unwrap();
        assert_eq!(s.try_push(AsciiGraphic::A), Err(AsciiGraphic::A));
        assert_eq!(s.as_printable_str().as_str(), "~");
        s.clear();
        assert!(s.is_empty());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_validates_the_same_constraints() {
        type Tag = HeaplessAscii<3, Alpha, AlphaNum>;
        let value: Tag = serde_json::from_str(r#""A12""#).unwrap();
        assert_eq!(serde_json::to_string(&value).unwrap(), r#""A12""#);
        for bad in [r#""1""#, r#""A-""#, r#""A123""#] {
            assert!(serde_json::from_str::<Tag>(bad).is_err());
        }
    }
}
