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

//! Public string APIs, including conversions between storage representations.

use std::borrow::Borrow;
use std::error::Error;
use std::ops::Bound::{Excluded, Included, Unbounded};

use amplify_ascii::{
    AlphaNum, AlphaUpper, AsciiChar, AsciiGraphic, AsciiPrintable, AsciiStr, InvalidAsciiChar,
};

#[test]
fn graphic_and_printable_agree_with_byte_classification() {
    for b in 0..=127u8 {
        let ch = AsciiChar::from_byte(b).unwrap();
        assert_eq!(ch.to_ascii_char(), ch);
        assert_eq!(ch.is_lowercase(), b.is_ascii_lowercase());
        assert_eq!(ch.is_alphanumeric(), b.is_ascii_alphanumeric());
        assert_eq!(ch.is_control(), b.is_ascii_control());
        assert_eq!(ch.is_graphic(), b.is_ascii_graphic());
        assert_eq!(AsciiGraphic::contains_char(char::from(b)), ch.is_graphic());
        assert_eq!(
            AsciiPrintable::contains_char(char::from(b)),
            ch.is_printable()
        );
        if let Ok(graphic) = AsciiGraphic::try_from(ch) {
            let printable = AsciiPrintable::from(graphic);
            assert_eq!(printable.as_byte(), b);
            assert_eq!(graphic.to_string(), char::from(b).to_string());
        }
    }
    assert!(!AsciiGraphic::contains_char('λ'));
    assert!(AsciiPrintable::contains_char(' '));
    assert!(!AsciiGraphic::contains_char(' '));
}

#[test]
fn validated_slices_borrow_the_original_bytes() {
    let text = "Rs+1";
    let s = AsciiStr::<AsciiGraphic>::try_from(text).unwrap();
    let bytes = text.as_bytes();
    assert_eq!(s.as_bytes(), bytes);
    #[cfg(feature = "serde")]
    assert_eq!(serde_json::to_string(&s).unwrap(), r#""Rs+1""#);
    assert_eq!(AsciiStr::try_from(bytes), Ok(s));
    let borrowed: &str = s.borrow();
    assert_eq!(borrowed.as_ptr(), text.as_ptr());
    let as_str: &str = s.as_ref();
    let as_bytes: &[u8] = s.as_ref();
    assert_eq!(as_str, <&str>::from(s));
    assert_eq!(as_bytes, <&[u8]>::from(s));
    assert_eq!(s, *text);
    assert_eq!(*text, s);
    assert_eq!(text, s);
    assert_eq!(s, *bytes);
    assert_eq!(s, bytes);
    assert_eq!(s.to_string(), text);
    assert_eq!(format!("{s:?}"), format!("{text:?}"));
    assert_eq!(s.get_ascii(text.len()), None);
    assert_eq!(s.slice(..=1).unwrap(), "Rs");
    assert_eq!(s.slice((Excluded(0), Unbounded)).unwrap(), "s+1");
    assert_eq!(s.slice((Included(3), Excluded(1))), None);
    assert_eq!(s.slice(..=usize::MAX), None);
    assert_eq!(s.slice((Excluded(usize::MAX), Unbounded)), None);
}

#[test]
fn typed_iterators_track_the_remaining_slice_from_both_ends() {
    let s = AsciiStr::<AsciiGraphic>::from_static("ABC123!");
    let mut chars = s.chars();
    assert_eq!(chars.size_hint(), (7, Some(7)));
    assert_eq!(chars.nth(1), Some(AsciiGraphic::B));
    assert_eq!(chars.nth_back(1), Some(AsciiGraphic::Three));
    assert_eq!(chars.as_str(), "C12");
    assert_eq!(chars.len(), 3);
    assert_eq!(chars.next_back(), Some(AsciiGraphic::Two));
    assert_eq!(chars.last(), Some(AsciiGraphic::One));
    let id = AsciiStr::<AlphaUpper, AlphaNum>::try_from_bytes(b"A12").unwrap();
    assert_eq!(id.ascii_chars().count(), 3);
    assert_eq!(id.ascii_chars().last(), Some(AsciiChar::Two));
}

#[test]
fn byte_errors_identify_the_failing_charsets_and_offsets() {
    type Id = AsciiStr<'static, AlphaUpper, AlphaNum>;
    for (input, pos, cause) in [
        (
            &b"1A"[..],
            0,
            InvalidAsciiChar::Disallowed {
                ch: AsciiChar::One,
                charset: AlphaUpper::CHARSET_NAME,
            },
        ),
        (
            &b"A!"[..],
            1,
            InvalidAsciiChar::Disallowed {
                ch: AsciiChar::Exclamation,
                charset: AlphaNum::CHARSET_NAME,
            },
        ),
        (&b"AA\xff"[..], 2, InvalidAsciiChar::NonAsciiByte(255)),
    ] {
        let err = Id::try_from_bytes(input).unwrap_err();
        assert_eq!(err.valid_up_to(), pos);
        assert_eq!(err.source().unwrap().downcast_ref(), Some(&cause));
        assert!(err.to_string().contains(&cause.to_string()));
    }
}

#[test]
#[should_panic(expected = "leading character")]
fn static_id_rejects_a_digit_at_the_start() {
    AsciiStr::<AlphaUpper, AlphaNum>::from_static("1A");
}

#[test]
#[should_panic(expected = "not allowed by AsciiCharset")]
fn static_id_rejects_disallowed_trailing_characters() {
    AsciiStr::<AlphaUpper, AlphaNum>::from_static("A!");
}

#[test]
#[should_panic(expected = "non-ASCII")]
fn static_id_rejects_unicode() {
    AsciiStr::<AsciiGraphic>::from_static("Aλ");
}

#[cfg(feature = "heapless")]
mod fixed {
    use super::*;
    use amplify_ascii::{AsciiError, HeaplessAscii, HeaplessAsciiError};

    type Name = HeaplessAscii<3, AsciiGraphic, AsciiGraphic, u8>;

    #[test]
    fn exact_capacity_and_borrowed_views() {
        let mut name = Name::default();
        assert!(name.is_empty());
        assert_eq!(name.capacity(), 3);
        for byte in b"c++" {
            name.try_push(AsciiGraphic::from_byte(*byte).unwrap())
                .unwrap();
        }
        assert_eq!(name.try_push(AsciiGraphic::A), Err(AsciiGraphic::A));
        assert_eq!(name, "c++".parse().unwrap());
        assert_eq!(name, Name::try_from(&b"c++"[..]).unwrap());
        assert_eq!(name.to_string(), "c++");
        let text: &str = name.as_ref();
        let bytes: &[u8] = name.as_ref();
        let borrowed: &str = name.borrow();
        assert_eq!(bytes, b"c++");
        assert_eq!(text.as_ptr(), bytes.as_ptr());
        assert_eq!(borrowed.as_ptr(), name.as_str().as_ptr());
        assert_eq!(name.as_printable_str().as_str(), text);
        name.clear();
        assert_eq!(name.try_push(AsciiGraphic::A), Ok(()));
        assert_eq!(name.as_str(), "A");
    }

    #[test]
    fn capacity_and_validation_failures_are_distinguishable() {
        let err = "four".parse::<Name>().unwrap_err();
        assert!(err.source().is_none());
        assert_eq!(err.to_string(), "ASCII length 4 exceeds capacity 3");
        let err = Name::try_from(&b"x\xff"[..]).unwrap_err();
        let HeaplessAsciiError::Ascii(inner) = err else {
            panic!("expected invalid byte")
        };
        assert_eq!(inner.pos, 1);
        assert_eq!(
            err.source().unwrap().downcast_ref::<AsciiError>(),
            Some(&inner)
        );
        assert_eq!(err.to_string(), inner.to_string());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_accepts_raw_bytes_and_reports_wrong_types() {
        use serde::Deserialize;
        use serde::de::value::{BytesDeserializer, Error};
        let decode = |b: &[u8]| Name::deserialize(BytesDeserializer::<Error>::new(b));
        assert_eq!(decode(b"a!").unwrap().as_str(), "a!");
        for invalid in [&b"a "[..], b"x\xff", b"full"] {
            assert!(decode(invalid).is_err());
        }
        let err = serde_json::from_str::<Name>("42").unwrap_err();
        assert!(err.to_string().contains("at most 3 bytes"));
    }
}

#[cfg(feature = "alloc")]
mod owned {
    use super::*;
    use amplify_ascii::{AsciiString, astr};
    use std::borrow::Cow;
    use std::rc::Rc;

    type Name = AsciiString<AsciiGraphic>;

    #[test]
    fn owned_conversions_preserve_bytes_and_charset() {
        let text = "c++";
        let bytes = text.as_bytes();
        let name: Name = text.parse().unwrap();
        assert_eq!(Name::try_from(text).unwrap(), name);
        assert_eq!(name.as_bytes(), bytes);
        assert_eq!(name.clone().into_bytes(), bytes);
        assert_eq!(&*name.clone().into_boxed_str(), text);
        assert_eq!(format!("{name:?}"), format!("{text:?}"));
        let view = AsciiStr::from(&name);
        assert_eq!(view, name);
        assert_eq!(name, view);
        assert_eq!(name, *text);
        assert_eq!(*text, name);
        assert_eq!(text, name);
        assert_eq!(name, bytes);
        assert_eq!(name, *bytes);
        assert_eq!(name, bytes.to_vec());
        assert_eq!(name, Cow::Borrowed(text));
        let as_str: &str = name.as_ref();
        let as_bytes: &[u8] = name.as_ref();
        let borrowed: &str = name.borrow();
        assert_eq!(as_str, borrowed);
        assert_eq!(as_bytes, bytes);
        assert_eq!(name.to_string(), text);
        assert_eq!(Name::try_from(bytes).unwrap(), name);
        assert_eq!(Name::try_from(Cow::Borrowed(text)).unwrap(), name);
        let owned = String::from(name.clone());
        assert_eq!(owned, name);
        assert_eq!(name, owned);
        assert_eq!(Name::try_from(owned).unwrap(), name);
        let raw = Vec::<u8>::from(name.clone());
        assert_eq!(Name::try_from(raw).unwrap(), name);
        let boxed: Box<str> = name.clone().into();
        assert_eq!(Name::try_from(boxed).unwrap(), name);
        let cow: Cow<'_, str> = name.clone().into();
        assert_eq!(Name::try_from(cow).unwrap(), name);
        let shared: Rc<str> = name.clone().into();
        assert_eq!(Name::try_from(shared).unwrap(), name);
        #[cfg(target_has_atomic = "ptr")]
        {
            let shared: std::sync::Arc<str> = name.clone().into();
            assert_eq!(Name::try_from(shared).unwrap(), name);
        }
        #[cfg(feature = "serde")]
        {
            let input: amplify_serde::DeserBorrowStr<'_> = name.clone().into();
            assert_eq!(Name::try_from(input).unwrap(), name);
        }
    }

    #[test]
    fn rejected_owned_buffers_are_returned_intact() {
        let raw = b"abc\xff".to_vec();
        let ptr = raw.as_ptr();
        let err = Name::from_utf8(raw).unwrap_err();
        assert_eq!(err.as_source().as_ptr(), ptr);
        let inner = err.ascii_error();
        assert_eq!(inner.pos, 3);
        assert_eq!(err.source().unwrap().downcast_ref(), Some(&inner));
        assert_eq!(err.to_string(), inner.to_string());
        assert_eq!(err.into_source(), b"abc\xff");
        let invalid = String::from("two words");
        let err = Name::from_string(invalid).unwrap_err();
        assert_eq!(err.ascii_error().pos, 3);
        assert_eq!(err.into_source(), "two words");
    }

    #[test]
    fn growing_and_shrinking_preserves_typed_characters() {
        let mut name = Name::new();
        name.reserve_exact(3);
        assert!(name.capacity() >= 3);
        name.try_push_str("").unwrap();
        name.try_push_str("ab").unwrap();
        name.try_insert(1, '!').unwrap();
        assert_eq!(name, "a!b");
        name.try_reserve(4).unwrap();
        name.try_reserve_exact(5).unwrap();
        name.extend([AsciiGraphic::C, AsciiGraphic::D]);
        name.extend([astr!("ef", AsciiGraphic)]);
        name.shrink_to(8);
        name.shrink_to_fit();
        assert_eq!(name, "a!bCDef");
        assert_eq!(name.last(), Some(AsciiGraphic::f));
        assert_eq!(name.ascii_chars().nth(1), Some(AsciiChar::Exclamation));
        assert_eq!(name.get_ascii(2), Some(AsciiChar::b));
        let copy: Name = name.chars().collect();
        assert_eq!(name, copy);
        name.clear();
        assert!(name.is_empty());
        assert_eq!(name.get_ascii(0), None);
    }
}
