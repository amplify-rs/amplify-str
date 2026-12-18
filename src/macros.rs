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

//! String constructor macros exported by `amplify_str`.

/// Shorthand constructor for owned `alloc::string::String` values.
///
/// Requires the `alloc` feature (enabled by default).
///
/// ## Examples
///
/// ```
/// use amplify_str::s;
///
/// let empty = s!();
/// let plain = s!("hello");
/// let formatted = s!("port: {}", 8080);
/// let converted = s!(42);
///
/// assert!(empty.is_empty());
/// assert_eq!(plain, "hello");
/// assert_eq!(formatted, "port: 8080");
/// assert_eq!(converted, "42");
/// ```
#[cfg(feature = "alloc")]
#[macro_export]
macro_rules! s {
    () => {
        $crate::__alloc::string::String::new()
    };
    ($fmt:literal, $($arg:tt)+) => {
        $crate::__alloc::format!($fmt, $($arg)+)
    };
    ($expr:expr) => {
        $crate::__alloc::string::ToString::to_string(&$expr)
    };
}
