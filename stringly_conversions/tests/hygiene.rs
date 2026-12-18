//! Macro hygiene integration tests under `#![no_std]` and `#![no_implicit_prelude]`.

#![no_std]
#![no_implicit_prelude]

struct HygieneId(u32);

impl ::core::str::FromStr for HygieneId {
    type Err = ::core::num::ParseIntError;

    fn from_str(s: &str) -> ::core::result::Result<Self, Self::Err> {
        s.parse().map(HygieneId)
    }
}

impl ::core::fmt::Display for HygieneId {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::write!(f, "{}", self.0)
    }
}

::stringly_conversions::impl_try_from_stringly_standard!(HygieneId);
::stringly_conversions::impl_into_stringly_standard!(HygieneId);

mod nested {
    pub struct Generic<T>(pub T);
}

impl ::core::str::FromStr for nested::Generic<u16> {
    type Err = ::core::num::ParseIntError;

    fn from_str(s: &str) -> ::core::result::Result<Self, Self::Err> {
        s.parse().map(nested::Generic)
    }
}

impl ::core::fmt::Display for nested::Generic<u16> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        ::core::write!(f, "{}", self.0)
    }
}

::stringly_conversions::impl_try_from_stringly_standard!(nested::Generic<u16>);
::stringly_conversions::impl_into_stringly_standard!(nested::Generic<u16>);

#[test]
fn macro_hygiene_and_local_types() {
    struct Local(u8);

    impl ::core::str::FromStr for Local {
        type Err = ::core::num::ParseIntError;

        fn from_str(s: &str) -> ::core::result::Result<Self, Self::Err> {
            s.parse().map(Local)
        }
    }

    impl ::core::fmt::Display for Local {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            ::core::write!(f, "{}", self.0)
        }
    }

    ::stringly_conversions::impl_try_from_stringly_standard!(Local);
    ::stringly_conversions::impl_into_stringly_standard!(Local);

    ::core::assert_eq!(
        <HygieneId as ::core::convert::TryFrom<&str>>::try_from("7")
            .unwrap()
            .0,
        7
    );
    ::core::assert_eq!(
        <nested::Generic<u16> as ::core::convert::TryFrom<&str>>::try_from("9")
            .unwrap()
            .0,
        9
    );
    ::core::assert_eq!(
        <Local as ::core::convert::TryFrom<&str>>::try_from("3")
            .unwrap()
            .0,
        3
    );
}

#[cfg(feature = "serde_str_helpers")]
#[test]
fn serde_integration() {
    #[derive(::serde::Deserialize)]
    #[serde(try_from = "::stringly_conversions::serde_str_helpers::DeserBorrowStr")]
    struct DeserNum(u32);

    impl ::core::str::FromStr for DeserNum {
        type Err = ::core::num::ParseIntError;

        fn from_str(s: &str) -> ::core::result::Result<Self, Self::Err> {
            s.parse().map(DeserNum)
        }
    }

    ::stringly_conversions::impl_try_from_stringly_standard!(DeserNum);

    let parsed: DeserNum = ::serde_json::from_str("\"1234\"").unwrap();
    ::core::assert_eq!(parsed.0, 1234);
}
