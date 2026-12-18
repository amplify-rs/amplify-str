---
sessionId: session-261217-221035-movj
---

# Requirements

### Overview & Goals
Introduce a top-level `amplify_str` umbrella crate in the `amplify-str` workspace alongside a zero-dependency `amplify_ascii` subcrate (`ascii/`), redesigned from first principles with clean, idiomatic Rust naming and a single generic ASCII string/slice model (dropping legacy `RString`, `RStr`, `RestrictedCharSet`, `AsciiSym`, `Caps`/`Small`/`Lodash`/`HexDec` naming, and external `ascii` crate baggage):
1. **`amplify_ascii` (`ascii/`)** provides a single generic borrowed slice **`AsciiStr<'a, C = AsciiChar, Rest = C>`** and owned string **`AsciiString<C = AsciiChar, Rest = C>`** parameterized by an **`AsciiCharset`** trait, **`AsciiChar`** (`0x00..=0x7F`), **`AsciiPrintable`** (`0x20..=0x7E`), 23 orthogonal restricted ASCII subset enums, zero-allocation **`InvalidAsciiChar`** / **`AsciiError`** / **`FromAsciiError<S>`**, compile-time validated **`astr!`**, and **`ascii!`** — all in **100% safe `#![no_std]` Rust** (`#![forbid(unsafe_code)]`).
2. **`amplify_str` (`.`)** serves as the top-level workspace umbrella crate re-exporting `amplify_ascii` (both as `ascii` and at crate root), `stringly_conversions`, optional `serde_str_helpers`, and the `s!` macro.
3. **Structured downstream adoption plan (without touching sibling repos)**: Keep all code edits strictly within `amplify-str`, while providing structured, repository-by-repository tasks (`# Downstream Adoption Tasks` and `MIGRATION.md`) detailing how `collections`, `confined`, `amplify`, `strict-encoding`, `strict-types`, and consumer crates adopt the new APIs either directly (`amplify_ascii` / `amplify_str`) or via `amplify` once it is updated.

### Scope
#### In Scope
- **New `amplify_ascii` subcrate (`ascii/`)**:
  - Unconditional `#![no_std]` (no-`alloc`) `charset` module: `AsciiCharset` trait (with `ALLOWED: [bool; 128]` lookup table for O(1) and `const` validation), `InvalidAsciiChar`, `AsciiChar` (`0x00..=0x7F`), `AsciiPrintable` (`0x20..=0x7E`), and 23 orthogonal subset enums (`Alpha*`, `Dec*`, `Hex*`, `AlphaNum*`) using consistent `Upper`/`Lower`/`Underscore` naming and consistent variant casing (`A..=Z` always uppercase, `a..=z` always lowercase).
  - Unconditional `#![no_std]` generic borrowed slice `AsciiStr<'a, C = AsciiChar, Rest = C>`, `AsciiError` (`Copy`, zero-allocation), `AsciiChars<'a, C>`, and compile-time checked `astr!` macro.
  - `alloc`-gated (default-enabled) generic owned string `AsciiString<C = AsciiChar, Rest = C>` wrapping `alloc::string::String`, `FromAsciiError<S>`, `ascii!` macro, zero-reallocation conversions (`String`, `Vec<u8>`, `Box<str>`, `Cow<'_, str>`), standard stringly conversions, and zero-copy `serde` support via `DeserBorrowStr`.
- **New root `amplify_str` umbrella crate (`.`)**:
  - Re-exports `amplify_ascii` (`pub use amplify_ascii as ascii;` and `pub use amplify_ascii::*;`), `stringly_conversions`, optional `serde_str_helpers`, and `s!`.
  - Updates workspace `Cargo.toml`, `README.md`, `.github/workflows/{build,test,lint}.yml`, and adds `MIGRATION.md` with structured downstream adoption tasks.

#### Out of Scope
- **Modifying any sibling repository** (`../collections`, `../confined`, `../amplify`, `../strict-encoding`, `../strict-types`) — downstream adoption is documented as structured tasks only, with zero files touched outside `/home/prime/Repositories/amplify-str`.
- Legacy type/trait/macro names (`RString`, `RStr`, `RestrictedCharSet`, `AsciiSym`, `HexDecCaps`, `AlphaSmall`, `ConfinedRString`, `rstr!`, `ascii_str!`) or unused legacy APIs from external `ascii` 1.1 (`CStr`/`CString`, `caret_encode`, `unsafe` unchecked constructors).
- Moving `Ident`, `TypeName`, `FieldName`, `VariantName`, `LibName`, or `IDENT_MAX_LEN` out of `../strict-types`.

### User Stories
- As a Rust developer, I want self-explanatory generic types `AsciiStr<'a, C = AsciiChar, Rest = C>` and `AsciiString<C = AsciiChar, Rest = C>` so `AsciiString` means any 7-bit ASCII string, `AsciiString<AsciiPrintable>` means printable ASCII, `AsciiString<HexLower>` means lowercase hex, and `AsciiString<AlphaUnderscore, AlphaNumUnderscore>` means an identifier string — without learning cryptic names like `RString` or `HexDecSmall`.
- As a `no_std` embedded developer, I want concise, compile-time validated `AsciiStr` literals via `astr!("...")`, O(1) character-set validation, and `Copy` zero-allocation errors (`InvalidAsciiChar`, `AsciiError`) with `--no-default-features`.
- As a maintainer of `collections`, `confined`, `amplify`, `strict-encoding`, `strict-types`, or downstream crates, I want a clear, ordered task list showing exactly how to adopt `amplify_ascii` / `amplify_str` directly or via `amplify` without touching those repositories prematurely.

### Functional Requirements
- **Character Sets (`amplify_ascii::charset`)**:
  - `AsciiCharset` defines `const CHARSET_NAME: &'static str` and `const ALLOWED: [bool; 128]`, enabling O(1) lookup and generic `const fn` validation across all subsets.
  - All 25 character-set enums (`AsciiChar`, `AsciiPrintable`, and 23 subsets) are `#[repr(u8)]` enums implementing `AsciiCharset`, `Copy`, `Ord`, `Eq`, `Hash`, `Default`, `Display`, `Debug`, `From<Self> for u8`, `From<Self> for char`, `From<Self> for AsciiChar` (for subsets), and `TryFrom<u8 | char | AsciiChar, Error = InvalidAsciiChar>`.
  - Variant naming is consistent across every enum: uppercase `'A'..='Z'` is always `A..=Z`, lowercase `'a'..='z'` is always `a..=z`, digits `'0'..='9'` are `Zero..=Nine`, `'.'` is `Dot`, `'-'` is `Dash`, and `'_'` is `Underscore`.
- **Generic `AsciiStr`, `astr!`, `AsciiString`, & `ascii!` (`amplify_ascii`)**:
  - `AsciiStr<'a, C = AsciiChar, Rest = C>` validates `&'a str` and `&'a [u8]` in `const fn` (`try_from_str`, `try_from_bytes`, `from_static`) without allocation, enforces `C` at byte `0` (when non-empty) and `Rest` at bytes `1..`, and exposes **`astr!`** (`astr!("...")`, `astr!("...", C)`, `astr!("...", C, Rest)`) for zero-allocation, compile-time validated `'static` slices (`AsciiStr<'static, C, Rest>`, analogous to `"..."` → `&'static str`) usable in `const`/`static` items and no-`alloc` `#![no_std]` code.
  - `AsciiString<C = AsciiChar, Rest = C>` wraps `String`, defaults to empty `""`, converts from/to `String` and `Vec<u8>` without reallocating, widens infallibly via `into_ascii(self) -> AsciiString`, exposes `alloc`-gated **`ascii!`** (constructing an owned heap-allocated `AsciiString<C, Rest>`, analogous to `s!("...")` → `String`, while delegating compile-time literal validation to `astr!`), provides fallible `try_push`/`try_push_str`/`try_insert`/`try_remove` plus infallible `pop_ascii` and `clear` for all `<C, Rest>`, and provides infallible typed `push(C)`/`pop()`/`insert(usize, C)`/`remove(usize) -> C`/`set(usize, C) -> C`/`chars()`/`FromIterator<C>` on homogeneous `AsciiString<C, C>`.
- **Umbrella Exports (`amplify_str`)**:
  - Re-exports `amplify_ascii` (as `ascii` and at crate root, including `astr!` and `ascii!`), `stringly_conversions`, optional `serde_str_helpers` (under `feature = "serde"`), and `s!` (under `feature = "alloc"`).

### Non-Functional Requirements
- **Zero `unsafe`**: `#![forbid(unsafe_code)]` and `missing_docs = "warn"` enforced across `amplify_ascii`, `amplify_str`, `serde_str_helpers`, and `stringly_conversions`.
- **Toolchain & Target Compatibility**: Drop legacy `1.85.0` MSRV maintenance and align `[workspace.package] rust-version` with `confined` and `amplify` (`1.100.0`, or `1.100.1` when the active compiler updates) on `edition = "2024"`, compiling cleanly across `stable`, `beta`, `nightly`, and `wasm32-unknown-unknown` for `--no-default-features`, `--no-default-features --features serde`, default (`alloc`), and `--all-features`.
- **Zero Non-Serde External Dependencies & Zero Error Allocation**: Neither `amplify_ascii` nor `amplify_str` adds external dependencies beyond optional `serde_core`, and `InvalidAsciiChar` and `AsciiError` are stack-only `Copy` types.

# Technical Design

### Current Implementation
- **`amplify-str` workspace**: Currently contains only `serde_str_helpers` and `stringly_conversions` (`edition = "2024"`, legacy `rust-version = "1.85.0"` in `Cargo.toml` and `.github/workflows/build.yml`, `unsafe_code = "forbid"`, `missing_docs = "warn"`) with no root `amplify_str` crate or `ascii/` subcrate, whereas sibling crates (`confined`, `amplify`) already target `rust-version = "1.100.0"` with no legacy MSRV constraint.
- **Ecosystem context (not modified here)**: `../collections` and `../confined` currently depend on unmaintained external `ascii = "1.1.0"`; `../confined` splits ASCII handling across `charset.rs` (`RestrictedCharSet`, `AsciiSym`, `AsciiPrintable`, and 19 `charset_enum!` types with inconsistent `Caps`/`Small`/`Lodash`/`HexDec` names and variant casing), `rstring.rs` (`RString<C1, C, MIN, MAX>` + heap-allocating `InvalidRString`), and `imp/ascii.rs`; and `../strict-types` carries legacy charset names plus an outdated `stl/Std@0.1.0.sty`.

### Key Decisions
1. **Single Generic `AsciiStr<'a, C = AsciiChar, Rest = C>` and `AsciiString<C = AsciiChar, Rest = C>`**: Every restricted string is an ASCII string over a character subset, and unrestricted 7-bit ASCII is simply the default parameter `C = AsciiChar`. Putting `<C = AsciiChar, Rest = C>` in positional order `[first, rest*]` lets 0-arg (`AsciiString`), 1-arg homogeneous (`AsciiString<HexLower>`), and 2-arg identifier (`AsciiString<AlphaUnderscore, AlphaNumUnderscore>`) forms all read naturally under one type name.
2. **Table-Driven `AsciiCharset` (`const ALLOWED: [bool; 128]`) + Inline-`const` `astr!`**: Exposing a 128-byte lookup table as an associated constant on `AsciiCharset` allows `AsciiStr::<C, Rest>::try_from_bytes`, `try_from_str`, and `from_static` to run in **generic `const fn` on stable Rust** with `#![forbid(unsafe_code)]`. Wrapping `from_static` inside inline `const { ... }` blocks in **`astr!`** guarantees compile-time failure for invalid literals even in ordinary `let` bindings (`let x = astr!("DEAD", HexLower);`), without requiring caller type annotations on 1-arg `astr!("hello")`.
3. **Orthogonal Charset & Variant Naming**: Replace `AsciiSym` with `AsciiChar`, `RestrictedCharSet` with `AsciiCharset`, `Caps`/`Small` with Rust-idiomatic `Upper`/`Lower`, `Lodash` with `Underscore`, `HexDecCaps`/`HexDecSmall` with `HexUpper`/`HexLower` plus case-insensitive `Hex` and symmetric `AlphaLowerNum`, and fix hex/lowercase enum variants so `A..=Z` always means `'A'..='Z'` and `a..=z` always means `'a'..='z'`.
4. **Zero-Allocation `Copy` Errors**: Replace `CharsetError`, `ToAsciiCharError`, `AsAsciiStrError`, `InvalidRStr`, and heap-allocating `InvalidRString` with `Copy` `InvalidAsciiChar` and `AsciiError { pos, cause }` (plus buffer-recovering `FromAsciiError<S>` for owned conversions).
5. **`amplify_ascii` Leaf Subcrate + `amplify_str` Umbrella**: Keep all ASCII/charset primitives in `ascii/` (`amplify_ascii`) with zero mandatory dependencies so low-level crates (`collections`, `confined`) can depend on `amplify_ascii` directly without circular dependencies, while `amplify_str` aggregates `amplify_ascii`, `stringly_conversions`, optional `serde_str_helpers`, and `s!` for general consumers and `amplify`.

### Proposed Changes
- **`amplify_ascii` (`ascii/`)**:
  - Implement `ascii/src/charset.rs`: `InvalidAsciiChar` (implementing `core::error::Error` unconditionally), `AsciiCharset` trait (with `#[diagnostic::on_unimplemented]`), and declarative macro `charset_enum!` generating `AsciiChar` (`0x00..=0x7F`), `AsciiPrintable` (`0x20..=0x7E`), and 23 subset enums with `const ALLOWED: [bool; 128]`, `const fn from_byte`, `const fn contains`, classification/case helpers on `AsciiChar`, `TryFrom<u8 | char | AsciiChar>`, and optional `serde` support.
  - Implement `ascii/src/str.rs`: `AsciiError` (implementing `core::error::Error` unconditionally, with `valid_up_to()`), `AsciiChars<'a, C>`, and `AsciiStr<'a, C, Rest>` with generic `const fn` constructors (`try_from_bytes`, `try_from_str` using a small safe UTF-8 scalar decoder on the cold error path, and `from_static`), `widen_ascii`, typed char accessors, `AsRef<str>`/`AsRef<[u8]>`/`Deref<Target = str>`, and zero-copy borrowed `serde`.
  - Implement `ascii/src/string.rs` (`feature = "alloc"`): `FromAsciiError<S>` and `AsciiString<C, Rest>` wrapping `String`, with zero-reallocation `from_string` / `from_utf8` / `into_string` / `into_bytes` / `into_ascii`, `try_reserve` / `try_reserve_exact`, fallible `<C, Rest>` mutations (`try_push`, `try_push_str`, `try_insert`, `try_remove` using Edition 2024 `let` chains cleanly) + infallible `pop_ascii`/`clear`, infallible homogeneous `AsciiString<C, C>` methods (`push`, `pop`, `insert`, `remove`, `set` via `String::replace_range`, `chars`, `FromIterator<C>`), generic conversions (`&str`, `&[u8]`, `String`, `Vec<u8>`, `Cow`, `Box<str>`, `Rc<str>`, `Arc<str>`, `AsciiStr`), and zero-copy `serde` via `DeserBorrowStr`.
  - Implement `ascii/src/macros.rs`: **`astr!`** (unconditional `#![no_std]` zero-allocation compile-time `AsciiStr<'static, C, Rest>` constructor usable in `const` / `static`) and **`ascii!`** (`alloc`-gated owned `AsciiString<C, Rest>` constructor built on `$crate::AsciiString::from($crate::astr!(...))`).
- **`amplify_str` (`.`)**:
  - Configure root `Cargo.toml` (`[package] name = "amplify_str"`, `[workspace] members = [".", "ascii", "serde_str_helpers", "stringly_conversions"]`, bumping `[workspace.package] rust-version` from `"1.85.0"` to `"1.100.0"`, or `"1.100.1"` as needed).
  - Implement `src/macros.rs` (`s!`) and `src/lib.rs` re-exporting `amplify_ascii::{self as ascii, *}`, `stringly_conversions`, and optional `serde_str_helpers`.
  - Update `README.md`, remove the `1.85.0` toolchain pin from `.github/workflows/build.yml` (`toolchain: [ nightly, beta, stable ]`), update `.github/workflows/{build,test,lint}.yml`, and add `MIGRATION.md` with structured downstream tasks.

### Data Models / Contracts
```rust
// === amplify_ascii (unconditional no_std) ===
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub enum InvalidAsciiChar {
    NonAsciiByte(u8),
    NonAsciiChar(char),
    Disallowed { ch: AsciiChar, charset: &'static str },
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub struct AsciiError {
    pub pos: usize,
    pub cause: InvalidAsciiChar,
}
impl AsciiError {
    pub const fn valid_up_to(self) -> usize { self.pos }
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` is not an ASCII character set",
    label = "expected an `AsciiCharset` enum such as `AsciiChar`, `AsciiPrintable`, or `HexLower`"
)]
pub trait AsciiCharset:
    Copy + Eq + Ord + core::hash::Hash + Default + Into<u8>
    + TryFrom<u8, Error = InvalidAsciiChar>
    + TryFrom<char, Error = InvalidAsciiChar>
    + core::fmt::Display + core::fmt::Debug
{
    const CHARSET_NAME: &'static str;
    const ALLOWED: [bool; 128];

    #[inline]
    fn contains(byte: u8) -> bool { byte < 128 && Self::ALLOWED[byte as usize] }
    #[inline]
    fn contains_char(ch: char) -> bool { u8::try_from(ch).is_ok_and(Self::contains) }
    #[inline]
    fn as_byte(self) -> u8 { self.into() }
    #[inline]
    fn as_char(self) -> char { self.into() as char }
}

#[derive(Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct AsciiStr<'a, C: AsciiCharset = AsciiChar, Rest: AsciiCharset = C> {
    s: &'a str,
    first: core::marker::PhantomData<C>,
    rest: core::marker::PhantomData<Rest>,
}

// Borrowed `'static` slice (unconditional `no_std`, zero allocation, usable in `const` / `static`):
#[macro_export]
macro_rules! astr {
    ($s:literal) => {
        const { $crate::AsciiStr::<$crate::AsciiChar, $crate::AsciiChar>::from_static($s) }
    };
    ($s:literal, $c:ty) => {
        const { $crate::AsciiStr::<$c, $c>::from_static($s) }
    };
    ($s:literal, $c:ty, $rest:ty) => {
        const { $crate::AsciiStr::<$c, $rest>::from_static($s) }
    };
}

// === amplify_ascii (feature = "alloc", default) ===
#[derive(Clone, Eq, PartialEq, Debug)]
pub struct FromAsciiError<S> {
    pub source: S,
    pub error: AsciiError,
}

#[derive(Clone, Default, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct AsciiString<C: AsciiCharset = AsciiChar, Rest: AsciiCharset = C> {
    s: alloc::string::String,
    first: core::marker::PhantomData<C>,
    rest: core::marker::PhantomData<Rest>,
}

// Owned `AsciiString` (requires `alloc`, compile-time validated via `astr!`, allocated at runtime):
#[cfg(feature = "alloc")]
#[macro_export]
macro_rules! ascii {
    ($($tt:tt)+) => {
        $crate::AsciiString::from($crate::astr!($($tt)+))
    };
}
```

**Complete 25-Charset Set (`amplify_ascii::charset`)**:
- **General ASCII (2)**: `AsciiChar` (`0x00..=0x7F`, default `A`), `AsciiPrintable` (`0x20..=0x7E`, default `A`).
- **Digits & Hexadecimal (5)**: `Dec` (`0-9`), `DecDot` (`.0-9`), `Hex` (`0-9A-Fa-f`), `HexUpper` (`0-9A-F`), `HexLower` (`0-9a-f`).
- **Alphabetic Mixed (4)**: `Alpha` (`A-Za-z`), `AlphaDot`, `AlphaDash`, `AlphaUnderscore`.
- **Alphabetic Uppercase (4)**: `AlphaUpper` (`A-Z`), `AlphaUpperDot`, `AlphaUpperDash`, `AlphaUpperUnderscore`.
- **Alphabetic Lowercase (4)**: `AlphaLower` (`a-z`), `AlphaLowerDot`, `AlphaLowerDash`, `AlphaLowerUnderscore`.
- **Alphanumeric (6)**: `AlphaNum` (`0-9A-Za-z`), `AlphaUpperNum` (`0-9A-Z`), `AlphaLowerNum` (`0-9a-z`), `AlphaNumDot`, `AlphaNumDash`, `AlphaNumUnderscore`.

**Cargo Features**:
- `amplify_ascii`:
  - `default = ["alloc"]`
  - `alloc`: Enables `AsciiString`, `FromAsciiError`, `ascii!`, and `serde_str_helpers?/alloc`.
  - `std`: `["alloc", "serde_core?/std"]` (all error types implement `core::error::Error` unconditionally in `#![no_std]`).
  - `serde`: `["dep:serde_core", "dep:serde_str_helpers"]`.
- `amplify_str`:
  - `default = ["alloc"]`
  - `alloc`: `["amplify_ascii/alloc", "stringly_conversions/alloc", "serde_str_helpers?/alloc"]` + `s!`.
  - `std`: `["alloc", "amplify_ascii/std", "serde_core?/std"]`.
  - `serde`: `["dep:serde_core", "dep:serde_str_helpers", "amplify_ascii/serde", "stringly_conversions/serde_str_helpers"]`.

### File Structure
All added and modified files reside strictly within `/home/prime/Repositories/amplify-str`:
```text
amplify-str/
├── Cargo.toml                         # Modified: add root [package] amplify_str + member "ascii"
├── README.md                          # Modified: document amplify_str & amplify_ascii in crate table
├── MIGRATION.md                       # Added: structured downstream adoption tasks & API mapping
├── .github/workflows/
│   ├── build.yml                      # Modified: feature checks (incl. no-alloc serde) for new crates
│   ├── test.yml                       # Modified: test matrix for amplify_ascii & amplify_str
│   └── lint.yml                       # Verified: fmt, clippy, rustdoc -D warnings across workspace
├── ascii/                             # Added: amplify_ascii subcrate
│   ├── Cargo.toml
│   ├── README.md
│   └── src/
│       ├── lib.rs                     # Exports charset, AsciiStr, AsciiString, errors, astr!, ascii!
│       ├── charset.rs                 # AsciiCharset, InvalidAsciiChar, AsciiChar, AsciiPrintable, subsets
│       ├── str.rs                     # AsciiStr<'a, C, Rest>, AsciiChars<'a, C>, AsciiError
│       ├── string.rs                  # AsciiString<C, Rest>, FromAsciiError<S>, conversions & serde
│       └── macros.rs                  # astr! (const no_std), ascii! (alloc)
├── src/                               # Added: amplify_str umbrella facade crate
│   ├── lib.rs                         # Re-exports amplify_ascii (as ascii + *), stringly_conversions, serde_str_helpers
│   └── macros.rs                      # s!
└── tests/                             # Added: integration tests for umbrella exports, charsets, astr!, ascii!, s!
    └── ascii.rs
```

### Architecture Diagram
`serde_str_helpers` and `stringly_conversions` remain independent helper crates inside the `amplify-str` workspace; `amplify_ascii` implements `AsciiCharset`, `AsciiChar`, all subset enums, `AsciiStr<'a, C, Rest>`, `astr!`, `AsciiString<C, Rest>`, and `ascii!`; and `amplify_str` serves as the workspace umbrella facade. Dashed nodes illustrate the planned future downstream adoption without any files in those external repositories being modified in this task.

```mermaid
graph TD
  subgraph Workspace["amplify-str workspace"]
    SH[serde_str_helpers] -.->|serde| AA["amplify_ascii: AsciiCharset, AsciiStr, AsciiString, astr!"]
    AA --> AS["amplify_str umbrella + s!"]
    SH -.->|serde| AS
    SC[stringly_conversions] --> AS
  end

  AA -.->|future Task 1| COL[collections]
  AA -.->|future Task 2| CF[confined]
  COL -.-> CF
  AS -.->|future Task 3| AMP[amplify]
  COL -.-> AMP
  CF -.-> AMP
  AMP -.->|future Task 4-5| ST["strict-encoding & strict-types"]
  AS -.->|direct path| APP[downstream crates]
  AMP -.->|via amplify path| APP
```

### Risks
- **Generic `const fn` Charset Validation on Stable Rust**: Calling trait methods inside `const fn` (`const_trait_impl`) remains nightly-only even on Rust `1.100.x`. *Mitigation*: Store `const ALLOWED: [bool; 128]` and `const CHARSET_NAME: &'static str` as associated constants on `AsciiCharset` and provide inherent `const fn from_byte` on `AsciiChar`, making `AsciiStr::<C, Rest>::try_from_bytes`, `try_from_str`, and `from_static` (`astr!`) 100% stable `const fn` with zero `unsafe`.
- **Macro Re-Export Hygiene (`astr!`, `ascii!`, `s!`)**: Re-exporting `astr!` and `ascii!` from `amplify_str` must work regardless of whether callers depend on `amplify_ascii` directly or only on `amplify_str`. *Mitigation*: Expand `$crate::AsciiStr` / `$crate::AsciiString` / `$crate::AsciiChar` inside `amplify_ascii` macros (which Rust resolves hygienically to `amplify_ascii` even when re-exported via `pub use amplify_ascii::{astr, ascii};` in `amplify_str`) and verify in `amplify-str/tests/ascii.rs` where `amplify_ascii` is not imported directly.
- **`missing_docs` & `RUSTDOCFLAGS="-D warnings"` Enforcement**: Workspace lints warn on missing docs and CI turns rustdoc warnings into hard errors. *Mitigation*: Document every generated charset enum, variant, error field, method, and macro arm thoroughly inside `charset_enum!` and module docs.

# Downstream Adoption Tasks

> **Boundary Rule**: None of the repositories below are touched during this `amplify-str` implementation. The tasks below define the exact follow-up work (and are also persisted to `MIGRATION.md` in `amplify-str`) to adopt `amplify_ascii` and `amplify_str` across the ecosystem in dependency order.

### Rollout Sequence & Adoption Modes
1. **Ecosystem Release Order**:
   `amplify-str` (`amplify_ascii` + `amplify_str`) → **Task 1: `collections`** → **Task 2: `confined`** → **Task 3: `amplify`** → **Task 4: `strict-encoding`** → **Task 5: `strict-types`** → **Task 6: Consumer Crates**.
2. **Two Consumer Adoption Paths**:
   - **Path A — Direct (`amplify_str` or `amplify_ascii`)**: Available immediately once `amplify-str` is published (or via `[patch.crates-io]`). Best for leaf/protocol crates that do not need full `amplify`, or `#![no_std]` crates needing only `AsciiStr`, `astr!`, charsets, or stringly helpers.
   - **Path B — Via `amplify` (`amplify::str`, `amplify::ascii`, `amplify::confined`)**: Available once **Tasks 1–3** land in `amplify`. Best for crates already depending on `amplify`, `confined`, `strict_encoding`, or `strict_types`.

### API & Naming Migration Reference
| Legacy (`ascii` / `confined` / `strict-types`) | New (`amplify_ascii` / `amplify_str` / `confined`) | Notes |
| --- | --- | --- |
| `ascii::AsciiChar` / `confined::AsciiSym` | `AsciiChar` | Single `#[repr(u8)]` enum (`0x00..=0x7F`, default `AsciiChar::A`) |
| `confined::RestrictedCharSet` | `AsciiCharset` | Table-driven (`CHARSET_NAME`, `ALLOWED: [bool; 128]`) |
| `ascii::AsciiStr` / *(no subset slice)* | `AsciiStr<'a, C = AsciiChar, Rest = C>` | Covers unrestricted & subset slices in `no_std` |
| `ascii::AsciiString` / unconfined `RString<C1, C>` | `AsciiString<C = AsciiChar, Rest = C>` | Single owned ASCII/subset string wrapping `String` |
| *(runtime `AsciiStr::from_ascii`)* / `rstr!` | `astr!("...")` / `astr!("...", C[, Rest])` | Compile-time `const` `AsciiStr<'static, ...>` |
| `AsciiString::from_ascii(...)` / `rstr!` | `ascii!("...")` / `ascii!("...", C[, Rest])` | Compile-time checked literal → `AsciiString` |
| `AlphaCaps`, `AlphaSmall`, `*Lodash` | `AlphaUpper`, `AlphaLower`, `*Underscore` | Plus symmetric `AlphaLowerNum` (`0-9a-z`) |
| `HexDecCaps`, `HexDecSmall` | `HexUpper`, `HexLower`, `Hex` | Variants `Zero..=Nine`, `A..=F`, `a..=f` (no `Ten..=Fifteen`) |
| `AlphaSmall::A` (`b'a'`) | `AlphaLower::a` (`b'a'`) | Uppercase always `A..=Z`; lowercase always `a..=z` |
| `ToAsciiCharError`, `CharsetError` | `InvalidAsciiChar` | `Copy`, zero-allocation (`NonAsciiByte`, `NonAsciiChar`, `Disallowed`) |
| `AsAsciiStrError`, `InvalidRString` (unconfined) | `AsciiError { pos, cause }` | `Copy`, zero-allocation; `err.valid_up_to()` returns `pos` |
| `confined::RString<C1, C, MIN, MAX>` | `Confined<AsciiString<C, Rest>, MIN, MAX>` | Unified with bounded `AsciiString` |
| `ConfinedRString`, `TinyRString`, `SmallRString`, ... | `ConfinedAscii`, `TinyAscii<C, Rest>`, `SmallAscii<C, Rest>`, ... | Parameterized `*Ascii` aliases replace `*RString` |
| `confined::InvalidRString` | `confined::ConfinedAsciiError` | `Copy` enum: `Ascii(AsciiError)` \| `Confinement(confined::Error)` |

---

### Task 1: `collections` (`../collections`) — Adopt `amplify_ascii` Directly
- **Dependencies (`Cargo.toml`)**:
  - Remove `ascii = "1.1.0"`.
  - Add `amplify_ascii = { version = "0.2.0", optional = true, default-features = false, features = ["alloc"] }`.
  - Update `[features]`: `ascii = ["dep:amplify_ascii"]` and forward `serde` via `"amplify_ascii?/serde"`.
- **Implementation (`src/lib.rs`, `src/asciistr.rs`)**:
  - Replace `pub extern crate ascii;` with `pub extern crate amplify_ascii as ascii;`.
  - Implement `CollectionBase` (`type Item = C`), `CollectionBytes`, `Collection`, and `CollectionCapacity` generically for all homogeneous `AsciiString<C, C>` where `C: AsciiCharset` (covering both unrestricted `AsciiString<AsciiChar>` and every homogeneous subset `AsciiString<HexLower>`, `AsciiString<AsciiPrintable>`, etc.).
- **Verification**: `cargo test --no-default-features` and `cargo test --all-features`.

### Task 2: `confined` (`../confined`) — Unify `Confined<AsciiString<C, Rest>, MIN, MAX>`
- **Dependencies (`Cargo.toml`)**:
  - Remove `ascii = "1.1.0"`; bump `collections-traits`.
  - Add unconditional `amplify_ascii = { version = "0.2.0", default-features = false }` so `AsciiCharset`, all 25 charsets, `AsciiStr`, and `astr!` are always available in `#![no_std]` even without `alloc`.
  - Enable `amplify_ascii/alloc` under `feature = "ascii"` (or `alloc`) and forward `serde` via `amplify_ascii/serde`.
- **Module Cleanup (`src/lib.rs`, delete `src/charset.rs` & `src/rstring.rs`)**:
  - Delete `src/charset.rs` and `src/rstring.rs`.
  - Re-export `pub use amplify_ascii::{self as ascii, *};` at crate root.
- **Unified Confinement (`src/imp/ascii.rs`, `src/aliases.rs`, `src/macros.rs`)**:
  - Define `#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)] pub enum ConfinedAsciiError { Ascii(AsciiError), Confinement(Error) }`.
  - Implement `Confined<AsciiString<C, Rest>, MIN, MAX>` (intentionally omitting `ItemLen` on `AsciiString` to avoid coherence conflicts with `Default` and zero-copy `Deserialize`):
    - `Default` for all `MIN..=MAX` bounds (filling `MIN` elements with `C::default()` at index `0` and `Rest::default()` at `1..MIN`).
    - Checked constructors (`try_from_str`, `try_from_bytes`, `TryFrom<&str | String | AsciiStr | AsciiString>`) and safe element methods (`first`, `last`, `set_first`, `set_last` when `MIN > 0`; `try_push`, `try_remove`, `try_pop`).
    - Zero-copy `serde::Deserialize` validating length `MIN..=MAX` and charset `<C, Rest>` before allocation.
  - Collapse `*Ascii` and `*RString` aliases in `src/aliases.rs` into one parameterized family:
    - `TinyAscii<C = AsciiChar, Rest = C>`, `SmallAscii<...>`, `MediumAscii<...>`, `LargeAscii<...>`, `ConfinedAscii<const MIN: usize = ZERO, const MAX: usize = U64MAX, C = AsciiChar, Rest = C>`, `NonEmptyAscii<const MAX: usize = U64MAX, C = AsciiChar, Rest = C>`.
  - Replace `rstr!` in `src/macros.rs` with `tiny_ascii!`, `small_ascii!`, `medium_ascii!`, and `confined_ascii!` validating charset membership at compile time via `astr!` and checking length bounds.
- **Verification**: Consolidate `tests/rstring.rs` into `tests/ascii.rs` and run `cargo test --no-default-features` and `cargo test --all-features`.

### Task 3: `amplify` (`../amplify`) — Expose `amplify_str` in the Facade
- **Dependencies (`Cargo.toml`)**:
  - Remove direct `ascii`, `stringly_conversions`, and `serde_str_helpers` dependencies; bump `collections-traits` and `confined`.
  - Add `amplify_str = { version = "0.2.0", default-features = false }` and wire features:
    - `alloc = ["amplify_str/alloc", ...]`
    - `std = ["alloc", "amplify_str/std", ...]`
    - `serde = ["amplify_str/serde", ...]`
    - `stringly_conversions = ["amplify_str/alloc"]` (or unconditional via `amplify_str::stringly_conversions`).
- **Facade Exports (`src/lib.rs`, `src/macros.rs`)**:
  - Add `pub extern crate amplify_str as str;` and `pub use amplify_str::ascii;`.
  - Re-export `amplify_str::{astr, stringly_conversions}` unconditionally, `amplify_str::ascii` under `alloc` (keeping a single unambiguous `s!` re-export between `collections::s` and `amplify_str::s`), and `amplify_str::serde_str_helpers` under `serde`.
- **Verification**: `cargo test --no-default-features` and `cargo test --all-features`.

### Task 4: `strict-encoding` (`../strict-encoding`) — Adopt via Updated `amplify` (or Direct)
- **Dependency Path (`Cargo.toml`)**:
  - **Preferred (via `amplify`)**: Bump `amplify` after Task 3 so `amplify::ascii::*` and `amplify::confined::*` provide all updated types.
  - *(Alternative direct path if decoupled from `amplify`)*: Depend on `amplify_ascii = "0.2"` + updated `confined`.
- **Serialization & Error Updates (`rust/src/{lib.rs, error.rs, embedded.rs}`)**:
  - Replace `InvalidRString` and external `ascii` error conversions in `DecodeError` with `AsciiError` / `ConfinedAsciiError`.
  - Implement `StrictType`, `StrictDumb`, `StrictSum`, `StrictEnum`, `StrictEncode`, and `StrictDecode` for all 25 `AsciiCharset` enums (`AsciiChar`, `AsciiPrintable`, and 23 subsets).
  - Merge the previously separate `Confined<AsciiString, MIN, MAX>` and `RString<C1, C, MIN, MAX>` implementations in `embedded.rs` into a single generic implementation on `Confined<AsciiString<C, Rest>, MIN, MAX>`.
- **Verification**: `cargo test --all-features` and `cargo clippy --all-targets -- -D warnings`.

### Task 5: `strict-types` (`../strict-types`) — Adopt via `amplify` & Regenerate Outdated STL
- **Dependency Path (`Cargo.toml`)**:
  - Bump `amplify` and `strict_encoding` (Tasks 3–4), importing charsets, `astr!`, and `ConfinedAscii` / `NonEmptyAscii` via `amplify::ascii::*` and `amplify::confined::*`.
- **Code Updates (`{src,staging/src}/{stl.rs, embedded.rs, ident.rs, writer.rs}`, `src/typelib/transpile.rs`)**:
  - Update all charset names and variant match arms (`AsciiSym` → `AsciiChar`, `AlphaCaps` → `AlphaUpper`, `AlphaSmall` → `AlphaLower`, `HexDecCaps` → `HexUpper`, `HexDecSmall` → `HexLower`, `*Lodash` → `*Underscore`, plus `Hex` and `AlphaLowerNum`; variants `Zero..=Nine`, `A..=Z`, `a..=z`).
  - Update `Ident` validation and conversions in `ident.rs` to validate borrowed `&str` directly via `AsciiStr::<AlphaUnderscore, AlphaNumUnderscore>::try_from_str` (zero heap allocation!) and map bounded identifier types to `NonEmptyAscii<100, AlphaUnderscore, AlphaNumUnderscore>`.
  - Replace `TypedWrite::register_rstring` with `TypedWrite::register_ascii`: emit `Ty::List(ty, sizing)` when `ty_first == ty_rest` (preventing `MIN = 0` subtraction underflow and representing homogeneous `AsciiString<C>` cleanly as a list) and `Ty::Tuple((ty_first, Ty::List(ty_rest, min-1..max-1)))` when `ty_first != ty_rest`.
- **STL Regeneration (`stl/Std@0.1.0.{sty,stl,vesper}`, `StrictTypes.*`)**:
  - Regenerate the outdated `Std` and `StrictTypes` STL artifacts and update `LIB_ID_STD` / `LIB_ID_STRICT_TYPES` constants.
- **Verification**: `cargo test --all-features` across workspace and verify STL roundtrip tests pass.

### Task 6: General Downstream Crates — Direct `amplify_str` vs. Via `amplify`
- **Option A — Adopt `amplify_str` (or `amplify_ascii`) Directly**:
  - Use when the crate does not otherwise need `amplify`, or before `amplify` is bumped:
    ```toml
    # Full string umbrella (alloc by default; add features = ["serde"] as needed)
    amplify_str = "0.2"
    # Or minimal no-alloc ASCII slices & charsets only:
    amplify_ascii = { version = "0.2", default-features = false }
    ```
  - Imports:
    ```rust
    use amplify_str::{AsciiStr, AsciiString, AsciiPrintable, HexLower, astr, ascii, s};
    use amplify_str::stringly_conversions::impl_try_from_stringly_standard;
    const PREFIX: AsciiStr<HexLower> = astr!("deadbeef", HexLower);
    ```
- **Option B — Adopt via `amplify` (Once Task 3 Lands)**:
  - Use when the crate already depends on `amplify`, `confined`, or `strict_types`:
    ```rust
    use amplify::ascii::{AsciiStr, AsciiString, AlphaUnderscore, AlphaNumUnderscore, astr, ascii};
    use amplify::confined::{TinyAscii, NonEmptyAscii, tiny_ascii};
    use amplify::s;

    const IDENT: AsciiStr<AlphaUnderscore, AlphaNumUnderscore> =
        astr!("my_field_1", AlphaUnderscore, AlphaNumUnderscore);
    let bounded: TinyAscii<AlphaUnderscore, AlphaNumUnderscore> = tiny_ascii!("my_field_1");
    ```

# Testing

### Validation Approach
Validate the `amplify-str` workspace (`amplify_ascii`, `amplify_str`, `serde_str_helpers`, `stringly_conversions`) strictly within `/home/prime/Repositories/amplify-str` across all feature combinations (`--no-default-features`, `--no-default-features --features serde`, default `alloc`, `--all-features`), `wasm32-unknown-unknown`, current `stable` (`1.100.x`), `beta`, and `nightly`, `clippy -D warnings`, and `rustdoc -D warnings` mirrored in `.github/workflows/{build,test,lint}.yml`.

### Key Scenarios
- **`no_std` / No-Alloc & `const` `astr!` Evaluation**: `cargo test --workspace --no-default-features` and `cargo check --workspace --no-default-features --target wasm32-unknown-unknown` succeed, exercising all 25 character sets (`AsciiChar`, `AsciiPrintable`, and 23 subsets), `astr!("hello")`, `astr!("deadbeef", HexLower)`, `astr!("foo_1", AlphaUnderscore, AlphaNumUnderscore)` in both `const` items and `let` bindings, borrowed `serde` deserialization of `AsciiStr<'de, C, Rest>` without `alloc`, and `Copy` `AsciiError`.
- **Generic `AsciiString<C, Rest>` & `ascii!` Operations**: Constructing `AsciiString` (`C = AsciiChar`), `AsciiString<AsciiPrintable>`, `AsciiString<HexLower>`, and `AsciiString<AlphaUpper, AlphaNum>` via `ascii!`, `&str`, `String`, `&[u8]`, and `Vec<u8>`; verifying zero-reallocation pointer preservation (`String` → `AsciiString<HexLower>` → `AsciiString` → `String`); mutating via `push`, `pop`, `set`, `insert`, `remove`, `try_push`, `try_remove`, and `pop_ascii`; and round-tripping through `serde_json` via `DeserBorrowStr`.
- **Umbrella Re-Export Hygiene (`amplify_str`)**: Importing `astr!`, `ascii!`, `s!`, `AsciiStr`, `AsciiString`, charsets, `stringly_conversions`, and `serde_str_helpers` solely through `amplify_str` without `amplify_ascii` in scope.

### Edge Cases
- **Multi-byte UTF-8 & Invalid Raw Bytes**: Multi-byte UTF-8 inputs (`"Юникод"`, `"Uникод"`, `"añb"`) report exact byte offset `pos` and `InvalidAsciiChar::NonAsciiChar(ch)` in `AsciiError`, ASCII subset violations report `InvalidAsciiChar::Disallowed { ch, charset }`, and raw high bytes (`b"\xFF"`) report `InvalidAsciiChar::NonAsciiByte(0xFF)` with zero heap allocation.
- **Compile-Time Rejection in `astr!` and `ascii!`**: `compile_fail` doctests verify that `let _ = astr!("Ю");`, `let _ = astr!("DEAD", HexLower);`, `let _ = astr!("1abc", AlphaUnderscore, AlphaNumUnderscore);`, and `let _ = ascii!("DEAD", HexLower);` all fail at **compile time** even outside `const` declarations.
- **`AsciiChar` vs `AsciiPrintable` & Variant Consistency**: Control bytes `0x00..=0x1F` and `0x7F` succeed in `AsciiChar` / `AsciiString` and fail in `AsciiPrintable` / `AsciiString<AsciiPrintable>`; `A` is always `0x41` and `a` is always `0x61` across every charset enum containing them.
- **Leading Character Shift on Removal**: Calling `try_remove(0)` on `"A1b"` in `AsciiString<AlphaUpper, AlphaNum>` fails with `AsciiError { pos: 0, cause: Disallowed { ch: AsciiChar::One, charset: "AlphaUpper" } }` and leaves `"A1b"` intact, whereas `pop_ascii()` on `"A"` succeeds and yields `""`.

### Test Changes
- Add unit tests and `compile_fail` doctests in `ascii/src/{charset,str,string,macros}.rs` covering `no_std`, no-alloc `serde`, `alloc`, all 25 charsets, `astr!`, and `ascii!`.
- Add integration tests in `amplify-str/tests/ascii.rs` exercising `amplify_str` umbrella exports, macro hygiene (`astr!`, `ascii!`, `s!`), `stringly_conversions`, and `serde_str_helpers`.

# Delivery Steps

### ✓ Step 1: Implement amplify_ascii no_std charsets, AsciiStr, and astr!
`amplify_ascii` compiles and passes tests with `--no-default-features` and `--no-default-features --features serde`, providing all 25 `AsciiCharset` enums, zero-allocation `AsciiStr<'a, C, Rest>`, and compile-time `astr!` validation.

- Create `ascii/Cargo.toml` (`name = "amplify_ascii"`, `rust-version.workspace = true`, edition `2024`, workspace lints `unsafe_code = "forbid"` and `missing_docs = "warn"`, features `default = ["alloc"]`, `alloc`, `std`, `serde`) and register `"ascii"` in root `Cargo.toml` (bumping `[workspace.package] rust-version` from `"1.85.0"` to `"1.100.0"`, or `"1.100.1"` as needed).
- Implement `ascii/src/charset.rs` defining `InvalidAsciiChar` (with unconditional `core::error::Error`), `AsciiCharset` (with `#[diagnostic::on_unimplemented]`, `CHARSET_NAME`, and `ALLOWED: [bool; 128]`), and all 25 orthogonal `#[repr(u8)]` enums (`AsciiChar`, `AsciiPrintable`, `Dec*`, `Hex*`, `Alpha*`, `AlphaUpper*`, `AlphaLower*`, `AlphaNum*`) with consistent `A..=Z`/`a..=z` variants, `const` conversions, `AsciiChar` classification helpers, and optional `serde` support.
- Implement `ascii/src/str.rs` (`AsciiError` with `valid_up_to()`, `AsciiChars<'a, C>`, and `AsciiStr<'a, C = AsciiChar, Rest = C>` with generic `const fn` byte/str/static validation, `widen_ascii`, typed accessors, and zero-copy borrowed `serde`) and `astr!` in `ascii/src/macros.rs` using inline `const { ... }` blocks for 1-, 2-, and 3-argument compile-time checks.
- Add unit tests and `compile_fail` doctests verifying all 128 ASCII codes, all 25 charsets, UTF-8/high-byte error positions, and compile-time rejection in `astr!`.

### ✓ Step 2: Implement alloc-gated AsciiString and ascii! in amplify_ascii
`amplify_ascii` supports owned `AsciiString<C, Rest>` with zero-reallocation buffer conversions, safe mutations, `ascii!` literal construction, and zero-copy `DeserBorrowStr` deserialization.

- Implement `ascii/src/string.rs` (`#[cfg(feature = "alloc")]`) with `FromAsciiError<S>` and `AsciiString<C = AsciiChar, Rest = C>` wrapping `alloc::string::String`, including zero-reallocation `from_string`, `from_utf8`, `into_string`, `into_bytes`, `into_ascii`, and `try_reserve`/`try_reserve_exact`.
- Implement fallible mutations (`try_push`, `try_push_str`, `try_insert`, `try_remove` using Edition 2024 `let` chains) and infallible `pop_ascii`/`clear` for all `<C, Rest>`, plus infallible homogeneous `AsciiString<C, C>` methods (`push`, `pop`, `insert`, `remove`, `set` via `String::replace_range`, `chars`, `FromIterator<C>`).
- Implement standard stringly `TryFrom`/`From` conversions (`&str`, `&[u8]`, `String`, `Vec<u8>`, `Box<str>`, `Cow<'_, str>`, `Rc<str>`, `Arc<str>`, `AsciiStr`), `DeserBorrowStr`-backed `Deserialize` and `Serialize`, and the `ascii!` macro in `ascii/src/macros.rs` delegating compile-time validation to `astr!`.
- Add `ascii/README.md` and `alloc` + `serde` unit/doc tests covering pointer-preserving conversions, `try_remove(0)` leading-char invariants, and JSON roundtrips.

### ✓ Step 3: Create amplify_str umbrella crate, workspace CI, and downstream MIGRATION.md
Root `amplify_str` re-exports the workspace crates (`amplify_ascii`, `stringly_conversions`, `serde_str_helpers`, `s!`), passes all workspace CI checks, and documents structured sibling-repo adoption tasks in `MIGRATION.md` without touching any external repository.

- Update root `Cargo.toml` to define `[package] name = "amplify_str"` alongside `[workspace] members = [".", "ascii", "serde_str_helpers", "stringly_conversions"]`, wiring `default = ["alloc"]`, `alloc`, `std`, and `serde` features cleanly.
- Implement `src/macros.rs` (`s!` macro) and `src/lib.rs` (`#![no_std]`, re-exporting `amplify_ascii as ascii`, `amplify_ascii::*`, `stringly_conversions`, and optional `serde_str_helpers`), plus integration tests in `tests/ascii.rs` verifying umbrella re-exports and `astr!` / `ascii!` / `s!` macro hygiene.
- Write `MIGRATION.md` in `amplify-str` with the structured adoption tasks and API mapping tables for `collections`, `confined`, `amplify`, `strict-encoding`, `strict-types`, and general downstream crates (covering both direct `amplify_str`/`amplify_ascii` adoption and adoption via `amplify`).
- Update `README.md` and `.github/workflows/{build,test,lint}.yml` (dropping `1.85.0` from `build.yml` so `toolchains` runs `[nightly, beta, stable]`) to check, test, clippy-lint, and rustdoc-verify `amplify_ascii` and `amplify_str` across `--no-default-features`, no-alloc `serde`, `--all-features`, and `wasm32-unknown-unknown`.