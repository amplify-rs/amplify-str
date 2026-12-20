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

//! Integration tests exercising `amplify_str` umbrella exports and macro hygiene without
//! importing `amplify_ascii` directly.

use core::fmt;
use core::str::FromStr;

use amplify_str::stringly::{impl_into_stringly_standard, impl_try_from_stringly_standard};
use amplify_str::{
    AlphaLowerNum, AlphaNumUnderscore, AlphaUnderscore, AsciiChar, AsciiCharset, AsciiError,
    AsciiPrintable, AsciiStr, Hex, HexLower, HexUpper, InvalidAsciiChar, astr,
};

const UMBRELLA_HOST: AsciiStr<'static> = astr!("localhost");
const UMBRELLA_HEX: AsciiStr<'static, HexLower> = astr!("deadbeef", HexLower);
const UMBRELLA_IDENT: AsciiStr<'static, AlphaUnderscore, AlphaNumUnderscore> =
    astr!("my_field_1", AlphaUnderscore, AlphaNumUnderscore);

struct PortWrapper(u16);

impl FromStr for PortWrapper {
    type Err = core::num::ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self)
    }
}

impl fmt::Display for PortWrapper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl_try_from_stringly_standard!(PortWrapper);
impl_into_stringly_standard!(PortWrapper);

fn charset_name<C: AsciiCharset>() -> &'static str {
    C::CHARSET_NAME
}

#[test]
fn umbrella_no_std_exports_and_astr() {
    assert_eq!(charset_name::<HexLower>(), "HexLower");
    assert_eq!(UMBRELLA_HOST, "localhost");
    assert_eq!(UMBRELLA_HEX, "deadbeef");
    assert_eq!(UMBRELLA_IDENT, "my_field_1");

    // Module re-export `amplify_str::ascii` works alongside macro re-exports.
    let via_mod: amplify_str::ascii::AsciiStr<'_, HexUpper> = astr!("CAFE01", HexUpper);
    assert_eq!(via_mod, "CAFE01");
    assert_eq!(via_mod.first(), Some(HexUpper::C));

    assert!(Hex::contains(b'F') && Hex::contains(b'f'));
    assert!(AlphaLowerNum::contains(b'9') && AlphaLowerNum::contains(b'z'));
    assert!(!AlphaLowerNum::contains(b'Z'));

    let err = AsciiStr::<AsciiPrintable>::try_from_str("ok\x07").unwrap_err();
    assert_eq!(
        err,
        AsciiError {
            pos: 2,
            cause: InvalidAsciiChar::Disallowed {
                ch: AsciiChar::Bell,
                charset: "AsciiPrintable",
            },
        }
    );

    assert_eq!(PortWrapper::try_from("8080").unwrap().0, 8080);
}

#[cfg(feature = "alloc")]
#[test]
fn umbrella_alloc_ascii_and_s_macros() {
    use amplify_str::{AsciiString, FromAsciiError, ascii, s};

    let empty = s!();
    assert!(empty.is_empty());
    assert_eq!(s!("hello"), "hello");
    assert_eq!(s!("val={}", 7), "val=7");

    let mut hex: AsciiString<HexLower> = ascii!("deadbeef", HexLower);
    hex.push(HexLower::a);
    assert_eq!(hex, "deadbeefa");

    let ident = ascii!("field_1", AlphaUnderscore, AlphaNumUnderscore);
    assert_eq!(ident, "field_1");

    let bad = s!("NOT_HEX_LOWER");
    let err: FromAsciiError<_> = AsciiString::<HexLower>::try_from(bad).unwrap_err();
    assert_eq!(err.error.pos, 0);
    assert_eq!(err.into_source(), "NOT_HEX_LOWER");

    let as_string = amplify_str::__alloc::string::String::from(PortWrapper(443));
    assert_eq!(as_string, "443");
}

#[cfg(feature = "serde")]
#[test]
fn umbrella_serde_helpers_and_ascii_roundtrip() {
    use amplify_str::serde::DeserBorrowStr;
    use serde::{Deserialize, Serialize};

    let borrowed: AsciiStr<'_, HexLower> = serde_json::from_str("\"0123abcd\"").unwrap();
    assert_eq!(borrowed, "0123abcd");

    let helper = DeserBorrowStr::from("8080");
    assert_eq!(PortWrapper::try_from(helper).unwrap().0, 8080);

    #[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
    struct Config<'a> {
        #[serde(borrow)]
        tag: AsciiStr<'a, AlphaUnderscore, AlphaNumUnderscore>,
        #[serde(with = "amplify_str::serde")]
        port: u16,
    }

    let raw = r#"{"tag":"node_1","port":"9735"}"#;
    let cfg: Config<'_> = serde_json::from_str(raw).unwrap();
    assert_eq!(cfg.tag, "node_1");
    assert_eq!(cfg.port, 9735);

    #[cfg(feature = "alloc")]
    {
        use amplify_str::{AsciiString, ascii};

        let encoded = serde_json::to_string(&cfg).unwrap();
        assert_eq!(encoded, raw);

        let owned: AsciiString<AlphaUnderscore, AlphaNumUnderscore> =
            ascii!("node_1", AlphaUnderscore, AlphaNumUnderscore);
        let owned_json = serde_json::to_string(&owned).unwrap();
        let decoded: AsciiString<AlphaUnderscore, AlphaNumUnderscore> =
            serde_json::from_str(&owned_json).unwrap();
        assert_eq!(decoded, owned);
    }
}

#[cfg(feature = "heapless")]
#[test]
fn heapless_feature_exports_the_same_types_through_both_paths() {
    use amplify_str::{AsciiGraphic, HeaplessAscii, HeaplessAsciiError, ascii};

    let text = astr!("c++", AsciiGraphic);
    let name: ascii::HeaplessAscii<3, ascii::AsciiGraphic> = HeaplessAscii::try_from(text).unwrap();
    assert_eq!(name.as_ascii_str(), text);
    assert_eq!(
        HeaplessAscii::<2, AsciiGraphic>::try_from(text),
        Err(HeaplessAsciiError::Capacity {
            len: 3,
            capacity: 2
        })
    );
    assert!(HeaplessAscii::<3, AsciiGraphic>::try_from("c +").is_err());
}
