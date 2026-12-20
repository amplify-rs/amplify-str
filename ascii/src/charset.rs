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

//! 7-bit ASCII character sets (`0x00..=0x7F`) and orthogonal restricted subsets.
//!
//! Every character set enum is `#[repr(u8)]`, implements [`AsciiCharset`], and exposes a
//! compile-time 128-byte lookup table ([`AsciiCharset::ALLOWED`]) for O(1) runtime and `const fn`
//! validation without heap allocation or `unsafe` code.

use core::fmt::{self, Write};

/// Error returned when a byte or character is not valid for a target [`AsciiCharset`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub enum InvalidAsciiChar {
    /// Byte is outside the 7-bit ASCII range (`0x80..=0xFF`).
    NonAsciiByte(u8),
    /// Unicode scalar value is outside the 7-bit ASCII range (`> '\x7F'`).
    NonAsciiChar(char),
    /// Valid 7-bit ASCII character is not a member of the requested subset `charset`.
    Disallowed {
        /// The rejected 7-bit ASCII character.
        ch: AsciiChar,
        /// Canonical name of the target [`AsciiCharset`] ([`AsciiCharset::CHARSET_NAME`]).
        charset: &'static str,
    },
}

impl fmt::Display for InvalidAsciiChar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonAsciiByte(byte) => {
                write!(f, "byte 0x{byte:02X} is outside 7-bit ASCII range")
            }
            Self::NonAsciiChar(ch) => {
                write!(
                    f,
                    "character {ch:?} (U+{:04X}) is outside 7-bit ASCII range",
                    *ch as u32
                )
            }
            Self::Disallowed { ch, charset } => {
                write!(
                    f,
                    "ASCII character {:?} (0x{:02X}) is not allowed in {charset} charset",
                    ch.as_char(),
                    ch.as_byte()
                )
            }
        }
    }
}

impl core::error::Error for InvalidAsciiChar {}

/// Trait implemented by [`AsciiChar`], [`AsciiPrintable`], and all restricted 7-bit ASCII
/// character-set enums.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an ASCII character set",
    label = "expected an `AsciiCharset` enum such as `AsciiChar`, `AsciiPrintable`, or `HexLower`"
)]
pub trait AsciiCharset:
    Copy
    + Eq
    + Ord
    + core::hash::Hash
    + Default
    + Into<u8>
    + Into<char>
    + Into<AsciiChar>
    + TryFrom<u8, Error = InvalidAsciiChar>
    + TryFrom<char, Error = InvalidAsciiChar>
    + fmt::Display
    + fmt::Debug
{
    /// Canonical name of this character set (for example `"AsciiChar"` or `"HexLower"`).
    const CHARSET_NAME: &'static str;

    /// Membership lookup table indexed by 7-bit ASCII byte (`0x00..=0x7F`).
    const ALLOWED: [bool; 128];

    /// Returns `true` if `byte` belongs to this character set.
    #[inline]
    fn contains(byte: u8) -> bool {
        byte < 128 && Self::ALLOWED[byte as usize]
    }

    /// Returns `true` if `ch` belongs to this character set.
    #[inline]
    fn contains_char(ch: char) -> bool {
        u8::try_from(ch).is_ok_and(Self::contains)
    }

    /// Converts an [`AsciiChar`] into `Self` if it belongs to this character set.
    #[inline]
    fn from_ascii_char(ch: AsciiChar) -> Result<Self, InvalidAsciiChar> {
        Self::try_from(ch.as_byte())
    }

    /// Returns the underlying 7-bit ASCII byte (`0x00..=0x7F`) of this character.
    #[inline]
    fn as_byte(self) -> u8 {
        Into::<u8>::into(self)
    }

    /// Returns this character as a Rust [`char`].
    #[inline]
    fn as_char(self) -> char {
        Into::<char>::into(self)
    }

    /// Widens this character into an unrestricted [`AsciiChar`].
    #[inline]
    fn to_ascii_char(self) -> AsciiChar {
        Into::<AsciiChar>::into(self)
    }
}

macro_rules! impl_charset_common {
    ($Name:ident) => {
        impl $Name {
            /// Canonical name of this character set.
            pub const CHARSET_NAME: &'static str = stringify!($Name);

            /// Converts a Rust [`char`] into `Self` if it belongs to this character set.
            #[inline]
            pub const fn from_char(ch: char) -> Result<Self, InvalidAsciiChar> {
                if ch.is_ascii() {
                    Self::from_byte(ch as u8)
                } else {
                    Err(InvalidAsciiChar::NonAsciiChar(ch))
                }
            }

            /// Returns `true` if `byte` belongs to this character set.
            #[inline]
            pub const fn contains(byte: u8) -> bool {
                byte < 128 && Self::ALLOWED[byte as usize]
            }

            /// Returns `true` if `ch` belongs to this character set.
            #[inline]
            pub const fn contains_char(ch: char) -> bool {
                ch.is_ascii() && Self::ALLOWED[ch as usize]
            }

            /// Returns the underlying 7-bit ASCII byte (`0x00..=0x7F`).
            #[inline]
            pub const fn as_byte(self) -> u8 {
                self as u8
            }

            /// Returns this character as a Rust [`char`].
            #[inline]
            pub const fn as_char(self) -> char {
                (self as u8) as char
            }
        }

        impl From<$Name> for u8 {
            #[inline]
            fn from(value: $Name) -> Self {
                value as u8
            }
        }

        impl From<$Name> for char {
            #[inline]
            fn from(value: $Name) -> Self {
                (value as u8) as char
            }
        }

        impl TryFrom<u8> for $Name {
            type Error = InvalidAsciiChar;

            #[inline]
            fn try_from(value: u8) -> Result<Self, Self::Error> {
                Self::from_byte(value)
            }
        }

        impl TryFrom<char> for $Name {
            type Error = InvalidAsciiChar;

            #[inline]
            fn try_from(value: char) -> Result<Self, Self::Error> {
                Self::from_char(value)
            }
        }

        impl fmt::Display for $Name {
            #[inline]
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_char(self.as_char())
            }
        }

        impl AsciiCharset for $Name {
            const CHARSET_NAME: &'static str = Self::CHARSET_NAME;
            const ALLOWED: [bool; 128] = Self::ALLOWED;
        }

        #[cfg(feature = "serde")]
        impl serde_core::Serialize for $Name {
            #[inline]
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde_core::Serializer,
            {
                serializer.serialize_char(self.as_char())
            }
        }

        #[cfg(feature = "serde")]
        impl<'de> serde_core::Deserialize<'de> for $Name {
            #[inline]
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde_core::Deserializer<'de>,
            {
                let ch = <char as serde_core::Deserialize<'de>>::deserialize(deserializer)?;
                Self::from_char(ch).map_err(serde_core::de::Error::custom)
            }
        }
    };
}

macro_rules! define_root_ascii_char {
    (
        $(#[$meta:meta])*
        pub enum $Name:ident {
            $(
                #[doc = $vdoc:literal]
                $(#[$vmeta:meta])*
                $Variant:ident = $val:expr
            ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[repr(u8)]
        #[allow(non_camel_case_types)]
        #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug, Default)]
        pub enum $Name {
            $(
                #[doc = $vdoc]
                $(#[$vmeta])*
                $Variant = $val,
            )+
        }

        impl $Name {
            /// Membership lookup table indexed by 7-bit ASCII byte (`0x00..=0x7F`).
            pub const ALLOWED: [bool; 128] = [true; 128];

            /// Converts a raw byte into [`AsciiChar`] if `byte <= 0x7F`.
            #[inline]
            pub const fn from_byte(byte: u8) -> Result<Self, InvalidAsciiChar> {
                match byte {
                    $( $val => Ok(Self::$Variant), )+
                    _ => Err(InvalidAsciiChar::NonAsciiByte(byte)),
                }
            }

            /// Identity conversion returning `self`.
            #[inline]
            pub const fn to_ascii_char(self) -> AsciiChar {
                self
            }

            /// Returns `true` if `self` is an ASCII alphabetic character (`'A'..='Z'` or `'a'..='z'`).
            #[inline]
            pub const fn is_alphabetic(self) -> bool {
                (self as u8).is_ascii_alphabetic()
            }

            /// Returns `true` if `self` is an ASCII alphanumeric character (`'0'..='9'`, `'A'..='Z'`, or `'a'..='z'`).
            #[inline]
            pub const fn is_alphanumeric(self) -> bool {
                (self as u8).is_ascii_alphanumeric()
            }

            /// Returns `true` if `self` is an ASCII decimal digit (`'0'..='9'`).
            #[inline]
            pub const fn is_digit(self) -> bool {
                (self as u8).is_ascii_digit()
            }

            /// Returns `true` if `self` is an ASCII hexadecimal digit (`'0'..='9'`, `'A'..='F'`, or `'a'..='f'`).
            #[inline]
            pub const fn is_hexdigit(self) -> bool {
                (self as u8).is_ascii_hexdigit()
            }

            /// Returns `true` if `self` is an uppercase ASCII letter (`'A'..='Z'`).
            #[inline]
            pub const fn is_uppercase(self) -> bool {
                (self as u8).is_ascii_uppercase()
            }

            /// Returns `true` if `self` is a lowercase ASCII letter (`'a'..='z'`).
            #[inline]
            pub const fn is_lowercase(self) -> bool {
                (self as u8).is_ascii_lowercase()
            }

            /// Returns `true` if `self` is an ASCII control character (`0x00..=0x1F` or `0x7F`).
            #[inline]
            pub const fn is_control(self) -> bool {
                (self as u8).is_ascii_control()
            }

            /// Returns `true` if `self` is a visible ASCII graphic character (`0x21..=0x7E`).
            #[inline]
            pub const fn is_graphic(self) -> bool {
                (self as u8).is_ascii_graphic()
            }

            /// Returns `true` if `self` is a printable ASCII character including space (`0x20..=0x7E`).
            #[inline]
            pub const fn is_printable(self) -> bool {
                matches!(self as u8, 0x20..=0x7E)
            }

            /// Returns `true` if `self` is an ASCII punctuation character.
            #[inline]
            pub const fn is_punctuation(self) -> bool {
                (self as u8).is_ascii_punctuation()
            }

            /// Returns `true` if `self` is an ASCII whitespace character (`' '`, `'\t'`, `'\n'`, `'\x0C'`, `'\r'`).
            #[inline]
            pub const fn is_whitespace(self) -> bool {
                (self as u8).is_ascii_whitespace()
            }

            /// Converts lowercase ASCII letters `'a'..='z'` to uppercase `'A'..='Z'`, leaving all
            /// other characters unchanged.
            #[inline]
            pub const fn to_uppercase(self) -> Self {
                match Self::from_byte((self as u8).to_ascii_uppercase()) {
                    Ok(ch) => ch,
                    Err(_) => self,
                }
            }

            /// Converts uppercase ASCII letters `'A'..='Z'` to lowercase `'a'..='z'`, leaving all
            /// other characters unchanged.
            #[inline]
            pub const fn to_lowercase(self) -> Self {
                match Self::from_byte((self as u8).to_ascii_lowercase()) {
                    Ok(ch) => ch,
                    Err(_) => self,
                }
            }

            /// Checks whether two ASCII characters match ignoring ASCII letter case.
            #[inline]
            pub const fn eq_ignore_case(self, other: Self) -> bool {
                (self as u8).eq_ignore_ascii_case(&(other as u8))
            }
        }

        impl_charset_common!($Name);
    };
}

macro_rules! charset_enum {
    (
        $(#[$meta:meta])*
        pub enum $Name:ident {
            $(
                #[doc = $vdoc:literal]
                $(#[$vmeta:meta])*
                $Variant:ident = $val:expr
            ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[repr(u8)]
        #[allow(non_camel_case_types)]
        #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug, Default)]
        pub enum $Name {
            $(
                #[doc = $vdoc]
                $(#[$vmeta])*
                $Variant = $val,
            )+
        }

        impl $Name {
            /// Membership lookup table indexed by 7-bit ASCII byte (`0x00..=0x7F`).
            pub const ALLOWED: [bool; 128] = {
                let mut table = [false; 128];
                $( table[$val as usize] = true; )+
                table
            };

            /// Converts a raw byte into `Self` if it belongs to this character set.
            #[inline]
            pub const fn from_byte(byte: u8) -> Result<Self, InvalidAsciiChar> {
                match byte {
                    $( $val => Ok(Self::$Variant), )+
                    _ => match AsciiChar::from_byte(byte) {
                        Ok(ch) => Err(InvalidAsciiChar::Disallowed {
                            ch,
                            charset: Self::CHARSET_NAME,
                        }),
                        Err(err) => Err(err),
                    },
                }
            }

            /// Converts an [`AsciiChar`] into `Self` if it belongs to this character set.
            #[inline]
            pub const fn from_ascii_char(ch: AsciiChar) -> Result<Self, InvalidAsciiChar> {
                Self::from_byte(ch as u8)
            }

            /// Widens `self` infallibly into an unrestricted [`AsciiChar`].
            #[inline]
            pub const fn to_ascii_char(self) -> AsciiChar {
                match self {
                    $( Self::$Variant => AsciiChar::$Variant, )+
                }
            }
        }

        impl From<$Name> for AsciiChar {
            #[inline]
            fn from(value: $Name) -> Self {
                value.to_ascii_char()
            }
        }

        impl TryFrom<AsciiChar> for $Name {
            type Error = InvalidAsciiChar;

            #[inline]
            fn try_from(ch: AsciiChar) -> Result<Self, Self::Error> {
                Self::from_ascii_char(ch)
            }
        }

        impl_charset_common!($Name);
    };
}

define_root_ascii_char! {
    /// Any 7-bit ASCII character (`0x00..=0x7F`).
    ///
    /// Defaults to [`AsciiChar::A`] (`0x41`).
    pub enum AsciiChar {
        /// Null (`0x00`, `NUL`).
        Null = 0x00,
        /// Start of Heading (`0x01`, `SOH`).
        Soh = 0x01,
        /// Start of Text (`0x02`, `STX`).
        Stx = 0x02,
        /// End of Text (`0x03`, `ETX`).
        Etx = 0x03,
        /// End of Transmission (`0x04`, `EOT`).
        Eot = 0x04,
        /// Enquiry (`0x05`, `ENQ`).
        Enq = 0x05,
        /// Acknowledge (`0x06`, `ACK`).
        Ack = 0x06,
        /// Bell (`0x07`, `BEL`).
        Bell = 0x07,
        /// Backspace (`0x08`, `BS`).
        BackSpace = 0x08,
        /// Horizontal Tab (`0x09`, `HT`, `'\t'`).
        Tab = 0x09,
        /// Line Feed (`0x0A`, `LF`, `'\n'`).
        LineFeed = 0x0A,
        /// Vertical Tab (`0x0B`, `VT`).
        VerticalTab = 0x0B,
        /// Form Feed (`0x0C`, `FF`).
        FormFeed = 0x0C,
        /// Carriage Return (`0x0D`, `CR`, `'\r'`).
        CarriageReturn = 0x0D,
        /// Shift Out (`0x0E`, `SO`).
        So = 0x0E,
        /// Shift In (`0x0F`, `SI`).
        Si = 0x0F,
        /// Data Link Escape (`0x10`, `DLE`).
        Dle = 0x10,
        /// Device Control 1 (`0x11`, `DC1`).
        Dc1 = 0x11,
        /// Device Control 2 (`0x12`, `DC2`).
        Dc2 = 0x12,
        /// Device Control 3 (`0x13`, `DC3`).
        Dc3 = 0x13,
        /// Device Control 4 (`0x14`, `DC4`).
        Dc4 = 0x14,
        /// Negative Acknowledge (`0x15`, `NAK`).
        Nak = 0x15,
        /// Synchronous Idle (`0x16`, `SYN`).
        Syn = 0x16,
        /// End of Transmission Block (`0x17`, `ETB`).
        Etb = 0x17,
        /// Cancel (`0x18`, `CAN`).
        Can = 0x18,
        /// End of Medium (`0x19`, `EM`).
        Em = 0x19,
        /// Substitute (`0x1A`, `SUB`).
        Sub = 0x1A,
        /// Escape (`0x1B`, `ESC`).
        Esc = 0x1B,
        /// File Separator (`0x1C`, `FS`).
        Fs = 0x1C,
        /// Group Separator (`0x1D`, `GS`).
        Gs = 0x1D,
        /// Record Separator (`0x1E`, `RS`).
        Rs = 0x1E,
        /// Unit Separator (`0x1F`, `US`).
        Us = 0x1F,
        /// Space (`' '`, `0x20`).
        Space = b' ',
        /// Exclamation mark (`'!'`, `0x21`).
        Exclamation = b'!',
        /// Double quote (`'"'`, `0x22`).
        Quotes = b'"',
        /// Number sign / hash (`'#'`, `0x23`).
        Hash = b'#',
        /// Dollar sign (`'$'`, `0x24`).
        Dollar = b'$',
        /// Percent sign (`'%'`, `0x25`).
        Percent = b'%',
        /// Ampersand (`'&'`, `0x26`).
        Ampersand = b'&',
        /// Apostrophe / single quote (`'\''`, `0x27`).
        Apostrophe = b'\'',
        /// Opening parenthesis (`'('`, `0x28`).
        ParenOpen = b'(',
        /// Closing parenthesis (`')'`, `0x29`).
        ParenClose = b')',
        /// Asterisk (`'*'`, `0x2A`).
        Asterisk = b'*',
        /// Plus sign (`'+'`, `0x2B`).
        Plus = b'+',
        /// Comma (`','`, `0x2C`).
        Comma = b',',
        /// Hyphen-minus / dash (`'-'`, `0x2D`).
        Dash = b'-',
        /// Period / dot (`'.'`, `0x2E`).
        Dot = b'.',
        /// Solidus / forward slash (`'/'`, `0x2F`).
        Slash = b'/',
        /// Digit `'0'` (`0x30`).
        Zero = b'0',
        /// Digit `'1'` (`0x31`).
        One = b'1',
        /// Digit `'2'` (`0x32`).
        Two = b'2',
        /// Digit `'3'` (`0x33`).
        Three = b'3',
        /// Digit `'4'` (`0x34`).
        Four = b'4',
        /// Digit `'5'` (`0x35`).
        Five = b'5',
        /// Digit `'6'` (`0x36`).
        Six = b'6',
        /// Digit `'7'` (`0x37`).
        Seven = b'7',
        /// Digit `'8'` (`0x38`).
        Eight = b'8',
        /// Digit `'9'` (`0x39`).
        Nine = b'9',
        /// Colon (`':'`, `0x3A`).
        Colon = b':',
        /// Semicolon (`';'`, `0x3B`).
        Semicolon = b';',
        /// Less-than sign (`'<'`, `0x3C`).
        Less = b'<',
        /// Equals sign (`'='`, `0x3D`).
        Equal = b'=',
        /// Greater-than sign (`'>'`, `0x3E`).
        Greater = b'>',
        /// Question mark (`'?'`, `0x3F`).
        Question = b'?',
        /// Commercial at (`'@'`, `0x40`).
        At = b'@',
        /// Uppercase `'A'` (`0x41`).
        #[default]
        A = b'A',
        /// Uppercase `'B'` (`0x42`).
        B = b'B',
        /// Uppercase `'C'` (`0x43`).
        C = b'C',
        /// Uppercase `'D'` (`0x44`).
        D = b'D',
        /// Uppercase `'E'` (`0x45`).
        E = b'E',
        /// Uppercase `'F'` (`0x46`).
        F = b'F',
        /// Uppercase `'G'` (`0x47`).
        G = b'G',
        /// Uppercase `'H'` (`0x48`).
        H = b'H',
        /// Uppercase `'I'` (`0x49`).
        I = b'I',
        /// Uppercase `'J'` (`0x4A`).
        J = b'J',
        /// Uppercase `'K'` (`0x4B`).
        K = b'K',
        /// Uppercase `'L'` (`0x4C`).
        L = b'L',
        /// Uppercase `'M'` (`0x4D`).
        M = b'M',
        /// Uppercase `'N'` (`0x4E`).
        N = b'N',
        /// Uppercase `'O'` (`0x4F`).
        O = b'O',
        /// Uppercase `'P'` (`0x50`).
        P = b'P',
        /// Uppercase `'Q'` (`0x51`).
        Q = b'Q',
        /// Uppercase `'R'` (`0x52`).
        R = b'R',
        /// Uppercase `'S'` (`0x53`).
        S = b'S',
        /// Uppercase `'T'` (`0x54`).
        T = b'T',
        /// Uppercase `'U'` (`0x55`).
        U = b'U',
        /// Uppercase `'V'` (`0x56`).
        V = b'V',
        /// Uppercase `'W'` (`0x57`).
        W = b'W',
        /// Uppercase `'X'` (`0x58`).
        X = b'X',
        /// Uppercase `'Y'` (`0x59`).
        Y = b'Y',
        /// Uppercase `'Z'` (`0x5A`).
        Z = b'Z',
        /// Opening square bracket (`'['`, `0x5B`).
        BracketOpen = b'[',
        /// Reverse solidus / backslash (`'\\'`, `0x5C`).
        Backslash = b'\\',
        /// Closing square bracket (`']'`, `0x5D`).
        BracketClose = b']',
        /// Circumflex accent / caret (`'^'`, `0x5E`).
        Caret = b'^',
        /// Low line / underscore (`'_'`, `0x5F`).
        Underscore = b'_',
        /// Grave accent / backtick (`'`'`, `0x60`).
        Grave = b'`',
        /// Lowercase `'a'` (`0x61`).
        a = b'a',
        /// Lowercase `'b'` (`0x62`).
        b = b'b',
        /// Lowercase `'c'` (`0x63`).
        c = b'c',
        /// Lowercase `'d'` (`0x64`).
        d = b'd',
        /// Lowercase `'e'` (`0x65`).
        e = b'e',
        /// Lowercase `'f'` (`0x66`).
        f = b'f',
        /// Lowercase `'g'` (`0x67`).
        g = b'g',
        /// Lowercase `'h'` (`0x68`).
        h = b'h',
        /// Lowercase `'i'` (`0x69`).
        i = b'i',
        /// Lowercase `'j'` (`0x6A`).
        j = b'j',
        /// Lowercase `'k'` (`0x6B`).
        k = b'k',
        /// Lowercase `'l'` (`0x6C`).
        l = b'l',
        /// Lowercase `'m'` (`0x6D`).
        m = b'm',
        /// Lowercase `'n'` (`0x6E`).
        n = b'n',
        /// Lowercase `'o'` (`0x6F`).
        o = b'o',
        /// Lowercase `'p'` (`0x70`).
        p = b'p',
        /// Lowercase `'q'` (`0x71`).
        q = b'q',
        /// Lowercase `'r'` (`0x72`).
        r = b'r',
        /// Lowercase `'s'` (`0x73`).
        s = b's',
        /// Lowercase `'t'` (`0x74`).
        t = b't',
        /// Lowercase `'u'` (`0x75`).
        u = b'u',
        /// Lowercase `'v'` (`0x76`).
        v = b'v',
        /// Lowercase `'w'` (`0x77`).
        w = b'w',
        /// Lowercase `'x'` (`0x78`).
        x = b'x',
        /// Lowercase `'y'` (`0x79`).
        y = b'y',
        /// Lowercase `'z'` (`0x7A`).
        z = b'z',
        /// Opening curly brace (`'{'`, `0x7B`).
        BraceOpen = b'{',
        /// Vertical bar / pipe (`'|'`, `0x7C`).
        Pipe = b'|',
        /// Closing curly brace (`'}'`, `0x7D`).
        BraceClose = b'}',
        /// Tilde (`'~'`, `0x7E`).
        Tilde = b'~',
        /// Delete (`0x7F`, `DEL`).
        Del = 0x7F,
    }
}

// Keep all 94 graphic characters identical in both enums.
macro_rules! printable_charsets {
    ($($variants:tt)*) => {
        charset_enum! {
            /// Printable 7-bit ASCII characters (`0x20..=0x7E`, space through tilde).
            pub enum AsciiPrintable {
                /// Space (`' '`, `0x20`).
                Space = b' ',
                $($variants)*
            }
        }

        charset_enum! {
            /// Graphic ASCII characters (`0x21..=0x7E`, excludes space).
            pub enum AsciiGraphic {
                $($variants)*
            }
        }
    };
}

printable_charsets! {
        /// Exclamation mark (`'!'`, `0x21`).
        Exclamation = b'!',
        /// Double quote (`'"'`, `0x22`).
        Quotes = b'"',
        /// Number sign / hash (`'#'`, `0x23`).
        Hash = b'#',
        /// Dollar sign (`'$'`, `0x24`).
        Dollar = b'$',
        /// Percent sign (`'%'`, `0x25`).
        Percent = b'%',
        /// Ampersand (`'&'`, `0x26`).
        Ampersand = b'&',
        /// Apostrophe / single quote (`'\''`, `0x27`).
        Apostrophe = b'\'',
        /// Opening parenthesis (`'('`, `0x28`).
        ParenOpen = b'(',
        /// Closing parenthesis (`')'`, `0x29`).
        ParenClose = b')',
        /// Asterisk (`'*'`, `0x2A`).
        Asterisk = b'*',
        /// Plus sign (`'+'`, `0x2B`).
        Plus = b'+',
        /// Comma (`','`, `0x2C`).
        Comma = b',',
        /// Hyphen-minus / dash (`'-'`, `0x2D`).
        Dash = b'-',
        /// Period / dot (`'.'`, `0x2E`).
        Dot = b'.',
        /// Solidus / forward slash (`'/'`, `0x2F`).
        Slash = b'/',
        /// Digit `'0'` (`0x30`).
        Zero = b'0',
        /// Digit `'1'` (`0x31`).
        One = b'1',
        /// Digit `'2'` (`0x32`).
        Two = b'2',
        /// Digit `'3'` (`0x33`).
        Three = b'3',
        /// Digit `'4'` (`0x34`).
        Four = b'4',
        /// Digit `'5'` (`0x35`).
        Five = b'5',
        /// Digit `'6'` (`0x36`).
        Six = b'6',
        /// Digit `'7'` (`0x37`).
        Seven = b'7',
        /// Digit `'8'` (`0x38`).
        Eight = b'8',
        /// Digit `'9'` (`0x39`).
        Nine = b'9',
        /// Colon (`':'`, `0x3A`).
        Colon = b':',
        /// Semicolon (`';'`, `0x3B`).
        Semicolon = b';',
        /// Less-than sign (`'<'`, `0x3C`).
        Less = b'<',
        /// Equals sign (`'='`, `0x3D`).
        Equal = b'=',
        /// Greater-than sign (`'>'`, `0x3E`).
        Greater = b'>',
        /// Question mark (`'?'`, `0x3F`).
        Question = b'?',
        /// Commercial at (`'@'`, `0x40`).
        At = b'@',
        /// Uppercase `'A'` (`0x41`).
        #[default]
        A = b'A',
        /// Uppercase `'B'` (`0x42`).
        B = b'B',
        /// Uppercase `'C'` (`0x43`).
        C = b'C',
        /// Uppercase `'D'` (`0x44`).
        D = b'D',
        /// Uppercase `'E'` (`0x45`).
        E = b'E',
        /// Uppercase `'F'` (`0x46`).
        F = b'F',
        /// Uppercase `'G'` (`0x47`).
        G = b'G',
        /// Uppercase `'H'` (`0x48`).
        H = b'H',
        /// Uppercase `'I'` (`0x49`).
        I = b'I',
        /// Uppercase `'J'` (`0x4A`).
        J = b'J',
        /// Uppercase `'K'` (`0x4B`).
        K = b'K',
        /// Uppercase `'L'` (`0x4C`).
        L = b'L',
        /// Uppercase `'M'` (`0x4D`).
        M = b'M',
        /// Uppercase `'N'` (`0x4E`).
        N = b'N',
        /// Uppercase `'O'` (`0x4F`).
        O = b'O',
        /// Uppercase `'P'` (`0x50`).
        P = b'P',
        /// Uppercase `'Q'` (`0x51`).
        Q = b'Q',
        /// Uppercase `'R'` (`0x52`).
        R = b'R',
        /// Uppercase `'S'` (`0x53`).
        S = b'S',
        /// Uppercase `'T'` (`0x54`).
        T = b'T',
        /// Uppercase `'U'` (`0x55`).
        U = b'U',
        /// Uppercase `'V'` (`0x56`).
        V = b'V',
        /// Uppercase `'W'` (`0x57`).
        W = b'W',
        /// Uppercase `'X'` (`0x58`).
        X = b'X',
        /// Uppercase `'Y'` (`0x59`).
        Y = b'Y',
        /// Uppercase `'Z'` (`0x5A`).
        Z = b'Z',
        /// Opening square bracket (`'['`, `0x5B`).
        BracketOpen = b'[',
        /// Reverse solidus / backslash (`'\\'`, `0x5C`).
        Backslash = b'\\',
        /// Closing square bracket (`']'`, `0x5D`).
        BracketClose = b']',
        /// Circumflex accent / caret (`'^'`, `0x5E`).
        Caret = b'^',
        /// Low line / underscore (`'_'`, `0x5F`).
        Underscore = b'_',
        /// Grave accent / backtick (`'`'`, `0x60`).
        Grave = b'`',
        /// Lowercase `'a'` (`0x61`).
        a = b'a',
        /// Lowercase `'b'` (`0x62`).
        b = b'b',
        /// Lowercase `'c'` (`0x63`).
        c = b'c',
        /// Lowercase `'d'` (`0x64`).
        d = b'd',
        /// Lowercase `'e'` (`0x65`).
        e = b'e',
        /// Lowercase `'f'` (`0x66`).
        f = b'f',
        /// Lowercase `'g'` (`0x67`).
        g = b'g',
        /// Lowercase `'h'` (`0x68`).
        h = b'h',
        /// Lowercase `'i'` (`0x69`).
        i = b'i',
        /// Lowercase `'j'` (`0x6A`).
        j = b'j',
        /// Lowercase `'k'` (`0x6B`).
        k = b'k',
        /// Lowercase `'l'` (`0x6C`).
        l = b'l',
        /// Lowercase `'m'` (`0x6D`).
        m = b'm',
        /// Lowercase `'n'` (`0x6E`).
        n = b'n',
        /// Lowercase `'o'` (`0x6F`).
        o = b'o',
        /// Lowercase `'p'` (`0x70`).
        p = b'p',
        /// Lowercase `'q'` (`0x71`).
        q = b'q',
        /// Lowercase `'r'` (`0x72`).
        r = b'r',
        /// Lowercase `'s'` (`0x73`).
        s = b's',
        /// Lowercase `'t'` (`0x74`).
        t = b't',
        /// Lowercase `'u'` (`0x75`).
        u = b'u',
        /// Lowercase `'v'` (`0x76`).
        v = b'v',
        /// Lowercase `'w'` (`0x77`).
        w = b'w',
        /// Lowercase `'x'` (`0x78`).
        x = b'x',
        /// Lowercase `'y'` (`0x79`).
        y = b'y',
        /// Lowercase `'z'` (`0x7A`).
        z = b'z',
        /// Opening curly brace (`'{'`, `0x7B`).
        BraceOpen = b'{',
        /// Vertical bar / pipe (`'|'`, `0x7C`).
        Pipe = b'|',
        /// Closing curly brace (`'}'`, `0x7D`).
        BraceClose = b'}',
        /// Tilde (`'~'`, `0x7E`).
        Tilde = b'~',
}

impl AsciiGraphic {
    /// Widens a graphic character to printable ASCII.
    pub const fn to_printable(self) -> AsciiPrintable {
        match AsciiPrintable::from_byte(self.as_byte()) {
            Ok(ch) => ch,
            Err(_) => unreachable!(),
        }
    }
}

impl From<AsciiGraphic> for AsciiPrintable {
    fn from(ch: AsciiGraphic) -> Self {
        ch.to_printable()
    }
}

// === Digits & Hexadecimal (5) ===

charset_enum! {
    /// Decimal digits (`'0'..='9'`).
    pub enum Dec {
        /// Digit `'0'`.
        #[default]
        Zero = b'0',
        /// Digit `'1'`.
        One = b'1',
        /// Digit `'2'`.
        Two = b'2',
        /// Digit `'3'`.
        Three = b'3',
        /// Digit `'4'`.
        Four = b'4',
        /// Digit `'5'`.
        Five = b'5',
        /// Digit `'6'`.
        Six = b'6',
        /// Digit `'7'`.
        Seven = b'7',
        /// Digit `'8'`.
        Eight = b'8',
        /// Digit `'9'`.
        Nine = b'9',
    }
}

charset_enum! {
    /// Decimal digits and period (`'.'`, `'0'..='9'`).
    pub enum DecDot {
        /// Period / dot (`'.'`).
        Dot = b'.',
        /// Digit `'0'`.
        #[default]
        Zero = b'0',
        /// Digit `'1'`.
        One = b'1',
        /// Digit `'2'`.
        Two = b'2',
        /// Digit `'3'`.
        Three = b'3',
        /// Digit `'4'`.
        Four = b'4',
        /// Digit `'5'`.
        Five = b'5',
        /// Digit `'6'`.
        Six = b'6',
        /// Digit `'7'`.
        Seven = b'7',
        /// Digit `'8'`.
        Eight = b'8',
        /// Digit `'9'`.
        Nine = b'9',
    }
}

charset_enum! {
    /// Case-insensitive hexadecimal digits (`'0'..='9'`, `'A'..='F'`, `'a'..='f'`).
    pub enum Hex {
        /// Digit `'0'`.
        #[default]
        Zero = b'0',
        /// Digit `'1'`.
        One = b'1',
        /// Digit `'2'`.
        Two = b'2',
        /// Digit `'3'`.
        Three = b'3',
        /// Digit `'4'`.
        Four = b'4',
        /// Digit `'5'`.
        Five = b'5',
        /// Digit `'6'`.
        Six = b'6',
        /// Digit `'7'`.
        Seven = b'7',
        /// Digit `'8'`.
        Eight = b'8',
        /// Digit `'9'`.
        Nine = b'9',
        /// Uppercase `'A'`.
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Lowercase `'a'`.
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
    }
}

charset_enum! {
    /// Uppercase hexadecimal digits (`'0'..='9'`, `'A'..='F'`).
    pub enum HexUpper {
        /// Digit `'0'`.
        #[default]
        Zero = b'0',
        /// Digit `'1'`.
        One = b'1',
        /// Digit `'2'`.
        Two = b'2',
        /// Digit `'3'`.
        Three = b'3',
        /// Digit `'4'`.
        Four = b'4',
        /// Digit `'5'`.
        Five = b'5',
        /// Digit `'6'`.
        Six = b'6',
        /// Digit `'7'`.
        Seven = b'7',
        /// Digit `'8'`.
        Eight = b'8',
        /// Digit `'9'`.
        Nine = b'9',
        /// Uppercase `'A'`.
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
    }
}

charset_enum! {
    /// Lowercase hexadecimal digits (`'0'..='9'`, `'a'..='f'`).
    pub enum HexLower {
        /// Digit `'0'`.
        #[default]
        Zero = b'0',
        /// Digit `'1'`.
        One = b'1',
        /// Digit `'2'`.
        Two = b'2',
        /// Digit `'3'`.
        Three = b'3',
        /// Digit `'4'`.
        Four = b'4',
        /// Digit `'5'`.
        Five = b'5',
        /// Digit `'6'`.
        Six = b'6',
        /// Digit `'7'`.
        Seven = b'7',
        /// Digit `'8'`.
        Eight = b'8',
        /// Digit `'9'`.
        Nine = b'9',
        /// Lowercase `'a'`.
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
    }
}

// === Alphabetic Mixed (4) ===

charset_enum! {
    /// Mixed-case ASCII letters (`'A'..='Z'`, `'a'..='z'`).
    pub enum Alpha {
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
        /// Lowercase `'a'`.
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

charset_enum! {
    /// Mixed-case ASCII letters and period (`'.'`, `'A'..='Z'`, `'a'..='z'`).
    pub enum AlphaDot {
        /// Period / dot (`'.'`).
        Dot = b'.',
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
        /// Lowercase `'a'`.
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

charset_enum! {
    /// Mixed-case ASCII letters and dash (`'-'`, `'A'..='Z'`, `'a'..='z'`).
    pub enum AlphaDash {
        /// Hyphen-minus / dash (`'-'`).
        Dash = b'-',
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
        /// Lowercase `'a'`.
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

charset_enum! {
    /// Mixed-case ASCII letters and underscore (`'A'..='Z'`, `'_'`, `'a'..='z'`).
    pub enum AlphaUnderscore {
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
        /// Low line / underscore (`'_'`).
        Underscore = b'_',
        /// Lowercase `'a'`.
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

// === Alphabetic Uppercase (4) ===

charset_enum! {
    /// Uppercase ASCII letters (`'A'..='Z'`).
    pub enum AlphaUpper {
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
    }
}

charset_enum! {
    /// Uppercase ASCII letters and period (`'.'`, `'A'..='Z'`).
    pub enum AlphaUpperDot {
        /// Period / dot (`'.'`).
        Dot = b'.',
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
    }
}

charset_enum! {
    /// Uppercase ASCII letters and dash (`'-'`, `'A'..='Z'`).
    pub enum AlphaUpperDash {
        /// Hyphen-minus / dash (`'-'`).
        Dash = b'-',
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
    }
}

charset_enum! {
    /// Uppercase ASCII letters and underscore (`'A'..='Z'`, `'_'`).
    pub enum AlphaUpperUnderscore {
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
        /// Low line / underscore (`'_'`).
        Underscore = b'_',
    }
}

// === Alphabetic Lowercase (4) ===

charset_enum! {
    /// Lowercase ASCII letters (`'a'..='z'`).
    pub enum AlphaLower {
        /// Lowercase `'a'`.
        #[default]
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

charset_enum! {
    /// Lowercase ASCII letters and period (`'.'`, `'a'..='z'`).
    pub enum AlphaLowerDot {
        /// Period / dot (`'.'`).
        Dot = b'.',
        /// Lowercase `'a'`.
        #[default]
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

charset_enum! {
    /// Lowercase ASCII letters and dash (`'-'`, `'a'..='z'`).
    pub enum AlphaLowerDash {
        /// Hyphen-minus / dash (`'-'`).
        Dash = b'-',
        /// Lowercase `'a'`.
        #[default]
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

charset_enum! {
    /// Lowercase ASCII letters and underscore (`'_'`, `'a'..='z'`).
    pub enum AlphaLowerUnderscore {
        /// Low line / underscore (`'_'`).
        Underscore = b'_',
        /// Lowercase `'a'`.
        #[default]
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

// === Alphanumeric (6) ===

charset_enum! {
    /// Mixed-case ASCII alphanumeric characters (`'0'..='9'`, `'A'..='Z'`, `'a'..='z'`).
    pub enum AlphaNum {
        /// Digit `'0'`.
        Zero = b'0',
        /// Digit `'1'`.
        One = b'1',
        /// Digit `'2'`.
        Two = b'2',
        /// Digit `'3'`.
        Three = b'3',
        /// Digit `'4'`.
        Four = b'4',
        /// Digit `'5'`.
        Five = b'5',
        /// Digit `'6'`.
        Six = b'6',
        /// Digit `'7'`.
        Seven = b'7',
        /// Digit `'8'`.
        Eight = b'8',
        /// Digit `'9'`.
        Nine = b'9',
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
        /// Lowercase `'a'`.
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

charset_enum! {
    /// Uppercase ASCII alphanumeric characters (`'0'..='9'`, `'A'..='Z'`).
    pub enum AlphaUpperNum {
        /// Digit `'0'`.
        Zero = b'0',
        /// Digit `'1'`.
        One = b'1',
        /// Digit `'2'`.
        Two = b'2',
        /// Digit `'3'`.
        Three = b'3',
        /// Digit `'4'`.
        Four = b'4',
        /// Digit `'5'`.
        Five = b'5',
        /// Digit `'6'`.
        Six = b'6',
        /// Digit `'7'`.
        Seven = b'7',
        /// Digit `'8'`.
        Eight = b'8',
        /// Digit `'9'`.
        Nine = b'9',
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
    }
}

charset_enum! {
    /// Lowercase ASCII alphanumeric characters (`'0'..='9'`, `'a'..='z'`).
    pub enum AlphaLowerNum {
        /// Digit `'0'`.
        Zero = b'0',
        /// Digit `'1'`.
        One = b'1',
        /// Digit `'2'`.
        Two = b'2',
        /// Digit `'3'`.
        Three = b'3',
        /// Digit `'4'`.
        Four = b'4',
        /// Digit `'5'`.
        Five = b'5',
        /// Digit `'6'`.
        Six = b'6',
        /// Digit `'7'`.
        Seven = b'7',
        /// Digit `'8'`.
        Eight = b'8',
        /// Digit `'9'`.
        Nine = b'9',
        /// Lowercase `'a'`.
        #[default]
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

charset_enum! {
    /// Mixed-case ASCII alphanumeric characters and period (`'.'`, `'0'..='9'`, `'A'..='Z'`, `'a'..='z'`).
    pub enum AlphaNumDot {
        /// Period / dot (`'.'`).
        Dot = b'.',
        /// Digit `'0'`.
        Zero = b'0',
        /// Digit `'1'`.
        One = b'1',
        /// Digit `'2'`.
        Two = b'2',
        /// Digit `'3'`.
        Three = b'3',
        /// Digit `'4'`.
        Four = b'4',
        /// Digit `'5'`.
        Five = b'5',
        /// Digit `'6'`.
        Six = b'6',
        /// Digit `'7'`.
        Seven = b'7',
        /// Digit `'8'`.
        Eight = b'8',
        /// Digit `'9'`.
        Nine = b'9',
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
        /// Lowercase `'a'`.
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

charset_enum! {
    /// Mixed-case ASCII alphanumeric characters and dash (`'-'`, `'0'..='9'`, `'A'..='Z'`, `'a'..='z'`).
    pub enum AlphaNumDash {
        /// Hyphen-minus / dash (`'-'`).
        Dash = b'-',
        /// Digit `'0'`.
        Zero = b'0',
        /// Digit `'1'`.
        One = b'1',
        /// Digit `'2'`.
        Two = b'2',
        /// Digit `'3'`.
        Three = b'3',
        /// Digit `'4'`.
        Four = b'4',
        /// Digit `'5'`.
        Five = b'5',
        /// Digit `'6'`.
        Six = b'6',
        /// Digit `'7'`.
        Seven = b'7',
        /// Digit `'8'`.
        Eight = b'8',
        /// Digit `'9'`.
        Nine = b'9',
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
        /// Lowercase `'a'`.
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

charset_enum! {
    /// Mixed-case ASCII alphanumeric characters and underscore (`'0'..='9'`, `'A'..='Z'`, `'_'`, `'a'..='z'`).
    pub enum AlphaNumUnderscore {
        /// Digit `'0'`.
        Zero = b'0',
        /// Digit `'1'`.
        One = b'1',
        /// Digit `'2'`.
        Two = b'2',
        /// Digit `'3'`.
        Three = b'3',
        /// Digit `'4'`.
        Four = b'4',
        /// Digit `'5'`.
        Five = b'5',
        /// Digit `'6'`.
        Six = b'6',
        /// Digit `'7'`.
        Seven = b'7',
        /// Digit `'8'`.
        Eight = b'8',
        /// Digit `'9'`.
        Nine = b'9',
        /// Uppercase `'A'`.
        #[default]
        A = b'A',
        /// Uppercase `'B'`.
        B = b'B',
        /// Uppercase `'C'`.
        C = b'C',
        /// Uppercase `'D'`.
        D = b'D',
        /// Uppercase `'E'`.
        E = b'E',
        /// Uppercase `'F'`.
        F = b'F',
        /// Uppercase `'G'`.
        G = b'G',
        /// Uppercase `'H'`.
        H = b'H',
        /// Uppercase `'I'`.
        I = b'I',
        /// Uppercase `'J'`.
        J = b'J',
        /// Uppercase `'K'`.
        K = b'K',
        /// Uppercase `'L'`.
        L = b'L',
        /// Uppercase `'M'`.
        M = b'M',
        /// Uppercase `'N'`.
        N = b'N',
        /// Uppercase `'O'`.
        O = b'O',
        /// Uppercase `'P'`.
        P = b'P',
        /// Uppercase `'Q'`.
        Q = b'Q',
        /// Uppercase `'R'`.
        R = b'R',
        /// Uppercase `'S'`.
        S = b'S',
        /// Uppercase `'T'`.
        T = b'T',
        /// Uppercase `'U'`.
        U = b'U',
        /// Uppercase `'V'`.
        V = b'V',
        /// Uppercase `'W'`.
        W = b'W',
        /// Uppercase `'X'`.
        X = b'X',
        /// Uppercase `'Y'`.
        Y = b'Y',
        /// Uppercase `'Z'`.
        Z = b'Z',
        /// Low line / underscore (`'_'`).
        Underscore = b'_',
        /// Lowercase `'a'`.
        a = b'a',
        /// Lowercase `'b'`.
        b = b'b',
        /// Lowercase `'c'`.
        c = b'c',
        /// Lowercase `'d'`.
        d = b'd',
        /// Lowercase `'e'`.
        e = b'e',
        /// Lowercase `'f'`.
        f = b'f',
        /// Lowercase `'g'`.
        g = b'g',
        /// Lowercase `'h'`.
        h = b'h',
        /// Lowercase `'i'`.
        i = b'i',
        /// Lowercase `'j'`.
        j = b'j',
        /// Lowercase `'k'`.
        k = b'k',
        /// Lowercase `'l'`.
        l = b'l',
        /// Lowercase `'m'`.
        m = b'm',
        /// Lowercase `'n'`.
        n = b'n',
        /// Lowercase `'o'`.
        o = b'o',
        /// Lowercase `'p'`.
        p = b'p',
        /// Lowercase `'q'`.
        q = b'q',
        /// Lowercase `'r'`.
        r = b'r',
        /// Lowercase `'s'`.
        s = b's',
        /// Lowercase `'t'`.
        t = b't',
        /// Lowercase `'u'`.
        u = b'u',
        /// Lowercase `'v'`.
        v = b'v',
        /// Lowercase `'w'`.
        w = b'w',
        /// Lowercase `'x'`.
        x = b'x',
        /// Lowercase `'y'`.
        y = b'y',
        /// Lowercase `'z'`.
        z = b'z',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verify_charset<C: AsciiCharset>(expected_name: &'static str, expected_count: usize) {
        assert_eq!(C::CHARSET_NAME, expected_name);

        let default = C::default();
        assert!(C::contains(default.as_byte()));
        assert!(C::contains_char(default.as_char()));
        assert_eq!(C::try_from(default.as_byte()), Ok(default));
        assert_eq!(C::try_from(default.as_char()), Ok(default));
        assert_eq!(C::from_ascii_char(default.to_ascii_char()), Ok(default));

        let mut count = 0;
        for byte in 0u8..=255 {
            let res = C::try_from(byte);
            if byte >= 128 {
                assert!(!C::contains(byte));
                assert_eq!(res, Err(InvalidAsciiChar::NonAsciiByte(byte)));
            } else if C::ALLOWED[byte as usize] {
                count += 1;
                assert!(C::contains(byte));
                assert!(C::contains_char(byte as char));
                let val = res.expect("allowed byte must convert");
                assert_eq!(val.as_byte(), byte);
                assert_eq!(val.as_char(), byte as char);
                let as_u8: u8 = val.into();
                let as_char: char = val.into();
                let as_ascii: AsciiChar = val.into();
                assert_eq!(as_u8, byte);
                assert_eq!(as_char, byte as char);
                assert_eq!(as_ascii.as_byte(), byte);
                assert_eq!(val.to_ascii_char().as_byte(), byte);
                assert_eq!(C::try_from(byte as char), Ok(val));
            } else {
                assert!(!C::contains(byte));
                assert!(!C::contains_char(byte as char));
                let ch = AsciiChar::from_byte(byte).unwrap();
                assert_eq!(
                    res,
                    Err(InvalidAsciiChar::Disallowed {
                        ch,
                        charset: expected_name,
                    })
                );
            }
        }
        assert_eq!(
            count, expected_count,
            "unexpected cardinality for {expected_name}"
        );

        assert_eq!(C::try_from('Ю'), Err(InvalidAsciiChar::NonAsciiChar('Ю')));
        assert!(!C::contains_char('Ю'));
    }

    #[test]
    fn all_charsets_exhaustive() {
        verify_charset::<AsciiChar>("AsciiChar", 128);
        verify_charset::<AsciiPrintable>("AsciiPrintable", 95);
        verify_charset::<AsciiGraphic>("AsciiGraphic", 94);

        verify_charset::<Dec>("Dec", 10);
        verify_charset::<DecDot>("DecDot", 11);
        verify_charset::<Hex>("Hex", 22);
        verify_charset::<HexUpper>("HexUpper", 16);
        verify_charset::<HexLower>("HexLower", 16);

        verify_charset::<Alpha>("Alpha", 52);
        verify_charset::<AlphaDot>("AlphaDot", 53);
        verify_charset::<AlphaDash>("AlphaDash", 53);
        verify_charset::<AlphaUnderscore>("AlphaUnderscore", 53);

        verify_charset::<AlphaUpper>("AlphaUpper", 26);
        verify_charset::<AlphaUpperDot>("AlphaUpperDot", 27);
        verify_charset::<AlphaUpperDash>("AlphaUpperDash", 27);
        verify_charset::<AlphaUpperUnderscore>("AlphaUpperUnderscore", 27);

        verify_charset::<AlphaLower>("AlphaLower", 26);
        verify_charset::<AlphaLowerDot>("AlphaLowerDot", 27);
        verify_charset::<AlphaLowerDash>("AlphaLowerDash", 27);
        verify_charset::<AlphaLowerUnderscore>("AlphaLowerUnderscore", 27);

        verify_charset::<AlphaNum>("AlphaNum", 62);
        verify_charset::<AlphaUpperNum>("AlphaUpperNum", 36);
        verify_charset::<AlphaLowerNum>("AlphaLowerNum", 36);
        verify_charset::<AlphaNumDot>("AlphaNumDot", 63);
        verify_charset::<AlphaNumDash>("AlphaNumDash", 63);
        verify_charset::<AlphaNumUnderscore>("AlphaNumUnderscore", 63);
    }

    #[test]
    fn variant_casing_and_control_boundaries() {
        assert_eq!(AsciiChar::default(), AsciiChar::A);
        assert_eq!(AsciiPrintable::default(), AsciiPrintable::A);

        // Uppercase `A` is always 0x41 and lowercase `a` is always 0x61 across every charset.
        assert_eq!(AsciiChar::A as u8, 0x41);
        assert_eq!(AsciiChar::a as u8, 0x61);
        assert_eq!(AsciiPrintable::A as u8, 0x41);
        assert_eq!(AsciiPrintable::a as u8, 0x61);
        assert_eq!(Hex::A as u8, 0x41);
        assert_eq!(Hex::a as u8, 0x61);
        assert_eq!(HexUpper::A as u8, 0x41);
        assert_eq!(HexLower::a as u8, 0x61);
        assert_eq!(AlphaUpper::A as u8, 0x41);
        assert_eq!(AlphaLower::a as u8, 0x61);
        assert_eq!(AlphaLowerNum::a as u8, 0x61);

        // Control bytes 0x00..=0x1F and 0x7F succeed in AsciiChar and fail in AsciiPrintable.
        for ctrl in (0x00u8..=0x1F).chain(core::iter::once(0x7F)) {
            let ch = AsciiChar::from_byte(ctrl).unwrap();
            assert!(ch.is_control());
            assert!(!ch.is_printable());
            assert_eq!(
                AsciiPrintable::try_from(ch),
                Err(InvalidAsciiChar::Disallowed {
                    ch,
                    charset: "AsciiPrintable",
                })
            );
        }

        // Classification and case conversion helpers on AsciiChar.
        assert!(AsciiChar::A.is_alphabetic());
        assert!(AsciiChar::A.is_uppercase());
        assert_eq!(AsciiChar::A.to_lowercase(), AsciiChar::a);
        assert_eq!(AsciiChar::z.to_uppercase(), AsciiChar::Z);
        assert!(AsciiChar::F.eq_ignore_case(AsciiChar::f));
        assert!(AsciiChar::Nine.is_digit());
        assert!(AsciiChar::f.is_hexdigit());
        assert!(AsciiChar::Space.is_printable());
        assert!(!AsciiChar::Space.is_graphic());
        assert!(AsciiChar::Space.is_whitespace());
        assert!(AsciiChar::Underscore.is_punctuation());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn charset_serde_no_alloc() {
        let parsed: HexLower = serde_json::from_str("\"f\"").unwrap();
        assert_eq!(parsed, HexLower::f);
        assert!(serde_json::from_str::<HexLower>("\"F\"").is_err());
        assert!(serde_json::from_str::<HexLower>("\"Ю\"").is_err());

        #[cfg(feature = "alloc")]
        {
            let json = serde_json::to_string(&HexLower::f).unwrap();
            assert_eq!(json, "\"f\"");
        }
    }
}
