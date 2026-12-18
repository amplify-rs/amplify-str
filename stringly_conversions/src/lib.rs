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

//! Declarative macros for converting custom types to and from standard string representations.
//!
//! Implementing [`FromStr`](core::str::FromStr) and [`Display`](core::fmt::Display) on a custom
//! type does not automatically provide [`TryFrom`] and [`From`] conversions for `&str`, `String`,
//! `Cow<'_, str>`, `Box<str>`, `Rc<str>`, or `Arc<str>`, and Rust's coherence rules prevent a
//! generic blanket `impl<S: Deref<Target = str>> TryFrom<S> for MyType`.
//!
//! This crate provides zero-dependency `#![no_std]` macros to generate those implementations
//! cleanly:
//!
//! - [`impl_try_from_stringly!`] and [`impl_try_from_stringly_standard!`]
//! - `impl_into_stringly!` (requires `alloc`) and [`impl_into_stringly_standard!`]
//!
//! ## Cargo Features
//!
//! - `alloc`: Enables conversions for heap-allocated string types (`String`, `Cow`, `Box`, `Rc`, `Arc`).
//! - `serde_str_helpers`: Enables conversions with `serde_str_helpers::DeserBorrowStr`.

#![no_std]

#[cfg(feature = "alloc")]
#[doc(hidden)]
pub extern crate alloc;

#[cfg(feature = "serde_str_helpers")]
#[doc(hidden)]
pub extern crate serde_str_helpers;

/// Implements [`TryFrom<From>`](core::convert::TryFrom) for `$to` in terms of
/// [`FromStr`](core::str::FromStr), where each `$from` dereferences to `str`.
///
/// Implementing these conversions via a generic blanket implementation is impossible due to
/// coherence conflicts with core's `impl<T, U: Into<T>> TryFrom<U> for T`.
///
/// For most use cases, prefer [`impl_try_from_stringly_standard!`], which invokes this macro for
/// all standard string representations enabled by crate features.
///
/// ## Example
///
/// ```
/// use core::str::FromStr;
/// use stringly_conversions::impl_try_from_stringly;
///
/// struct Port(u16);
///
/// impl FromStr for Port {
///     type Err = core::num::ParseIntError;
///     fn from_str(s: &str) -> Result<Self, Self::Err> {
///         s.parse().map(Port)
///     }
/// }
///
/// impl_try_from_stringly!(Port, &str);
///
/// assert_eq!(Port::try_from("8080").unwrap().0, 8080);
/// ```
#[macro_export]
macro_rules! impl_try_from_stringly {
    ($to:ty $(, $from:ty)+ $(,)?) => {
        $(
            impl ::core::convert::TryFrom<$from> for $to {
                type Error = <$to as ::core::str::FromStr>::Err;

                #[inline]
                fn try_from(value: $from) -> ::core::result::Result<Self, Self::Error> {
                    <$to as ::core::str::FromStr>::from_str(&value)
                }
            }
        )+
    };
}

#[cfg(all(feature = "alloc", target_has_atomic = "ptr"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_try_from_stringly_arc {
    ($type:ty) => {
        $crate::impl_try_from_stringly! {
            $type,
            $crate::alloc::sync::Arc<str>,
            $crate::alloc::sync::Arc<$crate::alloc::string::String>,
            $crate::alloc::sync::Arc<$crate::alloc::borrow::Cow<'_, str>>,
        }
    };
}

#[cfg(not(all(feature = "alloc", target_has_atomic = "ptr")))]
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_try_from_stringly_arc {
    ($type:ty) => {};
}

#[cfg(feature = "alloc")]
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_try_from_stringly_alloc {
    ($type:ty) => {
        $crate::impl_try_from_stringly! {
            $type,
            $crate::alloc::string::String,
            $crate::alloc::borrow::Cow<'_, str>,
            $crate::alloc::boxed::Box<str>,
            $crate::alloc::boxed::Box<$crate::alloc::string::String>,
            $crate::alloc::boxed::Box<$crate::alloc::borrow::Cow<'_, str>>,
            $crate::alloc::rc::Rc<str>,
            $crate::alloc::rc::Rc<$crate::alloc::string::String>,
            $crate::alloc::rc::Rc<$crate::alloc::borrow::Cow<'_, str>>,
        }
        $crate::__impl_try_from_stringly_arc!($type);
    };
}

#[cfg(not(feature = "alloc"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_try_from_stringly_alloc {
    ($type:ty) => {};
}

#[cfg(feature = "serde_str_helpers")]
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_try_from_stringly_serde {
    ($type:ty) => {
        $crate::impl_try_from_stringly!($type, $crate::serde_str_helpers::DeserBorrowStr<'_>,);
    };
}

#[cfg(not(feature = "serde_str_helpers"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_try_from_stringly_serde {
    ($type:ty) => {};
}

/// Implements [`TryFrom`](core::convert::TryFrom) for `$type` across standard stringly types using
/// [`FromStr`](core::str::FromStr).
///
/// Concrete generic types (such as `Foo<u32>`) and module paths are supported directly.
///
/// ## Supported types
///
/// Always enabled (`no_std`):
/// - `&str`
///
/// With the `alloc` feature:
/// - `String`
/// - `Cow<'_, str>`
/// - `Box<str>`, `Box<String>`, `Box<Cow<'_, str>>`
/// - `Rc<str>`, `Rc<String>`, `Rc<Cow<'_, str>>`
/// - `Arc<str>`, `Arc<String>`, `Arc<Cow<'_, str>>`
///
/// With the `serde_str_helpers` feature:
/// - `serde_str_helpers::DeserBorrowStr<'_>`
///
/// ## Example
///
/// ```
/// use core::str::FromStr;
/// use stringly_conversions::impl_try_from_stringly_standard;
///
/// struct Number<T>(T);
///
/// impl FromStr for Number<u32> {
///     type Err = core::num::ParseIntError;
///     fn from_str(s: &str) -> Result<Self, Self::Err> {
///         s.parse().map(Number)
///     }
/// }
///
/// impl_try_from_stringly_standard!(Number<u32>);
///
/// assert_eq!(Number::<u32>::try_from("42").unwrap().0, 42);
/// ```
#[macro_export]
macro_rules! impl_try_from_stringly_standard {
    ($type:ty $(,)?) => {
        $crate::impl_try_from_stringly!($type, &str);
        $crate::__impl_try_from_stringly_alloc!($type);
        $crate::__impl_try_from_stringly_serde!($type);
    };
}

/// Implements [`From<$from>`](core::convert::From) for each `$into` where `String: Into<$into>`
/// and `$from` implements [`Display`](core::fmt::Display).
///
/// Available when the `alloc` feature is enabled.
#[cfg(feature = "alloc")]
#[macro_export]
macro_rules! impl_into_stringly {
    ($from:ty $(, $into:ty)+ $(,)?) => {
        $(
            impl ::core::convert::From<$from> for $into {
                #[inline]
                fn from(value: $from) -> Self {
                    ::core::convert::Into::into(
                        $crate::alloc::string::ToString::to_string(&value),
                    )
                }
            }
        )+
    };
}

#[cfg(all(feature = "alloc", target_has_atomic = "ptr"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_into_stringly_arc {
    ($type:ty) => {
        $crate::impl_into_stringly! {
            $type,
            $crate::alloc::sync::Arc<str>,
            $crate::alloc::sync::Arc<$crate::alloc::string::String>,
        }

        impl ::core::convert::From<$type>
            for $crate::alloc::sync::Arc<$crate::alloc::borrow::Cow<'_, str>>
        {
            #[inline]
            fn from(value: $type) -> Self {
                $crate::alloc::sync::Arc::new($crate::alloc::borrow::Cow::Owned(
                    $crate::alloc::string::ToString::to_string(&value),
                ))
            }
        }
    };
}

#[cfg(not(all(feature = "alloc", target_has_atomic = "ptr")))]
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_into_stringly_arc {
    ($type:ty) => {};
}

#[cfg(feature = "alloc")]
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_into_stringly_alloc {
    ($type:ty) => {
        $crate::impl_into_stringly! {
            $type,
            $crate::alloc::string::String,
            $crate::alloc::borrow::Cow<'_, str>,
            $crate::alloc::boxed::Box<str>,
            $crate::alloc::boxed::Box<$crate::alloc::string::String>,
            $crate::alloc::rc::Rc<str>,
            $crate::alloc::rc::Rc<$crate::alloc::string::String>,
        }

        impl ::core::convert::From<$type>
            for $crate::alloc::boxed::Box<$crate::alloc::borrow::Cow<'_, str>>
        {
            #[inline]
            fn from(value: $type) -> Self {
                $crate::alloc::boxed::Box::new($crate::alloc::borrow::Cow::Owned(
                    $crate::alloc::string::ToString::to_string(&value),
                ))
            }
        }

        impl ::core::convert::From<$type>
            for $crate::alloc::rc::Rc<$crate::alloc::borrow::Cow<'_, str>>
        {
            #[inline]
            fn from(value: $type) -> Self {
                $crate::alloc::rc::Rc::new($crate::alloc::borrow::Cow::Owned(
                    $crate::alloc::string::ToString::to_string(&value),
                ))
            }
        }

        $crate::__impl_into_stringly_arc!($type);
    };
}

#[cfg(not(feature = "alloc"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_into_stringly_alloc {
    ($type:ty) => {};
}

#[cfg(all(feature = "alloc", feature = "serde_str_helpers"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_into_stringly_serde {
    ($type:ty) => {
        $crate::impl_into_stringly!($type, $crate::serde_str_helpers::DeserBorrowStr<'_>);
    };
}

#[cfg(not(all(feature = "alloc", feature = "serde_str_helpers")))]
#[doc(hidden)]
#[macro_export]
macro_rules! __impl_into_stringly_serde {
    ($type:ty) => {};
}

/// Implements [`From<$type>`](core::convert::From) into standard heap-allocated stringly types
/// using [`Display`](core::fmt::Display).
///
/// When the `alloc` feature is disabled, this macro expands to nothing so it can be invoked
/// unconditionally in crates with optional `alloc` support.
///
/// ## Supported types (with `alloc`)
///
/// - `String`
/// - `Cow<'_, str>`
/// - `Box<str>`, `Box<String>`, `Box<Cow<'_, str>>`
/// - `Rc<str>`, `Rc<String>`, `Rc<Cow<'_, str>>`
/// - `Arc<str>`, `Arc<String>`, `Arc<Cow<'_, str>>`
/// - `serde_str_helpers::DeserBorrowStr<'_>` (when `serde_str_helpers` is also enabled)
#[macro_export]
macro_rules! impl_into_stringly_standard {
    ($type:ty $(,)?) => {
        $crate::__impl_into_stringly_alloc!($type);
        $crate::__impl_into_stringly_serde!($type);
    };
}

#[cfg(test)]
mod tests {
    use core::fmt;

    #[cfg(feature = "alloc")]
    use alloc::{borrow::Cow, boxed::Box, rc::Rc, string::String, sync::Arc};

    struct Number(u32);

    impl_try_from_stringly_standard!(Number);
    impl_into_stringly_standard!(Number);

    impl core::str::FromStr for Number {
        type Err = core::num::ParseIntError;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            s.parse().map(Number)
        }
    }

    impl fmt::Display for Number {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}", self.0)
        }
    }

    struct Foo<T>(T);

    impl_try_from_stringly_standard!(Foo<u32>);
    impl_into_stringly_standard!(Foo<u32>);

    impl core::str::FromStr for Foo<u32> {
        type Err = core::num::ParseIntError;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            s.parse().map(Foo)
        }
    }

    impl fmt::Display for Foo<u32> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{}", self.0)
        }
    }

    #[test]
    fn parse_str() {
        assert_eq!(Number::try_from("42").unwrap().0, 42);
        assert_eq!(Foo::<u32>::try_from("42").unwrap().0, 42);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn parse_alloc() {
        assert_eq!(Number::try_from(String::from("42")).unwrap().0, 42);
        assert_eq!(Number::try_from(Cow::from("42")).unwrap().0, 42);
        assert_eq!(Number::try_from(Box::<str>::from("42")).unwrap().0, 42);
        assert_eq!(
            Number::try_from(Box::new(String::from("42"))).unwrap().0,
            42
        );
        assert_eq!(
            Number::try_from(Box::new(Cow::Borrowed("42"))).unwrap().0,
            42
        );
        assert_eq!(Number::try_from(Rc::<str>::from("42")).unwrap().0, 42);
        assert_eq!(Number::try_from(Rc::new(String::from("42"))).unwrap().0, 42);
        assert_eq!(
            Number::try_from(Rc::new(Cow::Borrowed("42"))).unwrap().0,
            42
        );
        assert_eq!(Number::try_from(Arc::<str>::from("42")).unwrap().0, 42);
        assert_eq!(
            Number::try_from(Arc::new(String::from("42"))).unwrap().0,
            42
        );
        assert_eq!(
            Number::try_from(Arc::new(Cow::Borrowed("42"))).unwrap().0,
            42
        );
    }

    #[cfg(feature = "serde_str_helpers")]
    #[test]
    fn test_serde_str_helpers() {
        assert_eq!(
            Number::try_from(serde_str_helpers::DeserBorrowStr::from("42"))
                .unwrap()
                .0,
            42
        );
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn display() {
        assert_eq!(&*String::from(Number(42)), "42");
        assert_eq!(&*Cow::<'_, str>::from(Number(42)), "42");
        assert_eq!(&*Box::<str>::from(Number(42)), "42");
        assert_eq!(&**Box::<String>::from(Number(42)), "42");
        assert_eq!(&**Box::<Cow<'_, str>>::from(Number(42)), "42");
        assert_eq!(&*Rc::<str>::from(Number(42)), "42");
        assert_eq!(&**Rc::<String>::from(Number(42)), "42");
        assert_eq!(&**Rc::<Cow<'_, str>>::from(Number(42)), "42");
        assert_eq!(&*Arc::<str>::from(Number(42)), "42");
        assert_eq!(&**Arc::<String>::from(Number(42)), "42");
        assert_eq!(&**Arc::<Cow<'_, str>>::from(Number(42)), "42");
        assert_eq!(&*String::from(Foo(42u32)), "42");

        #[cfg(feature = "serde_str_helpers")]
        assert_eq!(serde_str_helpers::DeserBorrowStr::from(Number(42)), "42");
    }
}
