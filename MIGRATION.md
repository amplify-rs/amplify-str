# Downstream Adoption & Migration Guide

This document defines the structured, repository-by-repository adoption plan for migrating the `rust-amplify` and `strict-types` ecosystem off the unmaintained external `ascii` crate (`1.1.0`) and legacy `RString` / `RestrictedCharSet` APIs onto **`amplify_ascii`** and **`amplify_str`**.

---

## Rollout Sequence & Consumer Adoption Paths

### 1. Ecosystem Release Order

1. **`amplify-str` workspace** (`amplify_ascii` + `amplify_str` + `serde_str_helpers` + `stringly_conversions`)
2. **Task 1 — `collections` (`collections-traits`)**: Adopt `amplify_ascii` directly and implement collection traits on homogeneous `AsciiString<C, C>`.
3. **Task 2 — `confined`**: Replace `charset.rs`, `rstring.rs`, and external `ascii` with `amplify_ascii` and unify bounded strings under `Confined<AsciiString<C, Rest>, MIN, MAX>`.
4. **Task 3 — `amplify`**: Re-export `amplify_str` (`amplify::str`, `amplify::ascii`) and route `stringly_conversions` / `serde_str_helpers` through `amplify_str`.
5. **Task 4 — `strict-encoding`**: Implement strict encoding/decoding on all 25 `AsciiCharset` enums and generic `Confined<AsciiString<C, Rest>, MIN, MAX>`.
6. **Task 5 — `strict-types`**: Update charset names/variants, zero-allocation `Ident` validation, `TypedWrite::register_ascii`, and regenerate `Std` / `StrictTypes` STL artifacts.
7. **Task 6 — Downstream Consumer Crates**: Adopt either directly (`amplify_str` / `amplify_ascii`) or via updated `amplify`.

### 2. Two Consumer Adoption Paths

- **Path A — Direct (`amplify_str` or `amplify_ascii`)**:
  Available immediately. Recommended for leaf/protocol crates that do not need full `amplify`, or allocator-free `#![no_std]` crates needing only `AsciiStr`, `astr!`, charsets, or stringly helpers.
- **Path B — Via `amplify` (`amplify::str`, `amplify::ascii`, `amplify::confined`)**:
  Available once **Tasks 1–3** land in `amplify`. Recommended for crates already depending on `amplify`, `confined`, `strict_encoding`, or `strict_types`.

---

## API & Naming Migration Reference

| Legacy (`ascii` / `confined` / `strict-types`) | New (`amplify_ascii` / `amplify_str` / `confined`) | Notes |
| --- | --- | --- |
| `ascii::AsciiChar` / `confined::AsciiSym` | `AsciiChar` | Single `#[repr(u8)]` enum (`0x00..=0x7F`, default `AsciiChar::A`) |
| `confined::AsciiPrintable` | `AsciiPrintable` | Printable 7-bit ASCII (`0x20..=0x7E`, default `AsciiPrintable::A`) |
| `confined::RestrictedCharSet` | `AsciiCharset` | Table-driven (`CHARSET_NAME`, `ALLOWED: [bool; 128]`) for O(1) & `const fn` checks |
| `ascii::AsciiStr` / *(no subset slice)* | `AsciiStr<'a, C = AsciiChar, Rest = C>` | Unconditional `#![no_std]` borrowed slice covering unrestricted & subset ASCII |
| `ascii::AsciiString` / unconfined `RString<C1, C>` | `AsciiString<C = AsciiChar, Rest = C>` | Single `alloc`-gated owned string wrapping `String` |
| *(runtime `AsciiStr::from_ascii`)* / `rstr!` | `astr!("...")` / `astr!("...", C[, Rest])` | Zero-allocation compile-time `const` `AsciiStr<'static, C, Rest>` |
| `AsciiString::from_ascii(...)` / `rstr!` | `ascii!("...")` / `ascii!("...", C[, Rest])` | Compile-time validated literal → owned `AsciiString<C, Rest>` |
| `AlphaCaps`, `AlphaSmall`, `*Lodash` | `AlphaUpper`, `AlphaLower`, `*Underscore` | Idiomatic Rust naming + symmetric `AlphaLowerNum` (`0-9a-z`) |
| `HexDecCaps`, `HexDecSmall` | `HexUpper`, `HexLower`, `Hex` | Variants `Zero..=Nine`, `A..=F`, `a..=f` (no `Ten..=Fifteen`) |
| `AlphaSmall::A` (`b'a'`) | `AlphaLower::a` (`b'a'`) | Uppercase `'A'..='Z'` is always `A..=Z`; lowercase `'a'..='z'` is always `a..=z` |
| `ToAsciiCharError`, `CharsetError` | `InvalidAsciiChar` | `Copy`, zero-allocation (`NonAsciiByte`, `NonAsciiChar`, `Disallowed`) |
| `AsAsciiStrError`, `InvalidRString` (unconfined) | `AsciiError { pos, cause }` | `Copy`, zero-allocation; `err.valid_up_to()` returns `pos` |
| `ascii::FromAsciiError<O>` | `FromAsciiError<S> { source, error }` | Zero-reallocation buffer recovery (`into_source()`, `ascii_error()`) |
| `confined::RString<C1, C, MIN, MAX>` | `Confined<AsciiString<C, Rest>, MIN, MAX>` | Unified bounded ASCII & restricted-subset strings |
| `ConfinedRString`, `TinyRString`, `SmallRString`, ... | `ConfinedAscii`, `TinyAscii<C, Rest>`, `SmallAscii<C, Rest>`, ... | Single parameterized `*Ascii` alias family |
| `confined::InvalidRString` | `confined::ConfinedAsciiError` | `Copy` enum: `Ascii(AsciiError)` \| `Confinement(confined::Error)` |

### Complete 25-Charset Inventory (`amplify_ascii::charset`)

- **General ASCII (2)**: `AsciiChar` (`0x00..=0x7F`), `AsciiPrintable` (`0x20..=0x7E`)
- **Digits & Hexadecimal (5)**: `Dec` (`0-9`), `DecDot` (`.0-9`), `Hex` (`0-9A-Fa-f`), `HexUpper` (`0-9A-F`), `HexLower` (`0-9a-f`)
- **Alphabetic Mixed (4)**: `Alpha` (`A-Za-z`), `AlphaDot`, `AlphaDash`, `AlphaUnderscore`
- **Alphabetic Uppercase (4)**: `AlphaUpper` (`A-Z`), `AlphaUpperDot`, `AlphaUpperDash`, `AlphaUpperUnderscore`
- **Alphabetic Lowercase (4)**: `AlphaLower` (`a-z`), `AlphaLowerDot`, `AlphaLowerDash`, `AlphaLowerUnderscore`
- **Alphanumeric (6)**: `AlphaNum` (`0-9A-Za-z`), `AlphaUpperNum` (`0-9A-Z`), `AlphaLowerNum` (`0-9a-z`), `AlphaNumDot`, `AlphaNumDash`, `AlphaNumUnderscore`

---

## Structured Repository Tasks

### Task 1: `collections` (`../collections`) — Adopt `amplify_ascii` Directly

- **`Cargo.toml`**:
  - Remove `ascii = "1.1.0"`.
  - Add `amplify_ascii = { version = "0.2.0", optional = true, default-features = false, features = ["alloc"] }`.
  - Update `[features]`: `ascii = ["dep:amplify_ascii"]` and forward `serde` via `"amplify_ascii?/serde"`.
- **`src/lib.rs` & `src/asciistr.rs`**:
  - Replace `pub extern crate ascii;` with `pub extern crate amplify_ascii as ascii;`.
  - Implement `CollectionBase` (`type Item = C`), `CollectionBytes`, `Collection`, and `CollectionCapacity` generically for all homogeneous `AsciiString<C, C>` where `C: AsciiCharset` (covering `AsciiString<AsciiChar>`, `AsciiString<AsciiPrintable>`, `AsciiString<HexLower>`, etc. in one generic implementation).
- **Verification**:
  - `cargo test --no-default-features`
  - `cargo test --all-features`

---

### Task 2: `confined` (`../confined`) — Unify `Confined<AsciiString<C, Rest>, MIN, MAX>`

- **`Cargo.toml`**:
  - Remove `ascii = "1.1.0"`; bump `collections-traits`.
  - Add unconditional `amplify_ascii = { version = "0.2.0", default-features = false }` so `AsciiCharset`, all 25 charsets, `AsciiStr`, and `astr!` are always available in `#![no_std]` even without `alloc`.
  - Enable `amplify_ascii/alloc` under `feature = "ascii"` (or `alloc`) and forward `serde` via `amplify_ascii/serde`.
- **Module Cleanup (`src/lib.rs`, delete `src/charset.rs` & `src/rstring.rs`)**:
  - Delete `src/charset.rs` and `src/rstring.rs`.
  - Re-export `pub use amplify_ascii::{self as ascii, *};` at crate root.
- **Unified Confinement (`src/imp/ascii.rs`, `src/aliases.rs`, `src/macros.rs`)**:
  - Define `#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)] pub enum ConfinedAsciiError { Ascii(AsciiError), Confinement(Error) }`.
  - Implement `Confined<AsciiString<C, Rest>, MIN, MAX>` (omitting `ItemLen` on `AsciiString` to avoid coherence conflicts with `Default` and zero-copy `Deserialize`):
    - `Default` for all `MIN..=MAX` bounds (filling `MIN` elements with `C::default()` at index `0` and `Rest::default()` at `1..MIN`).
    - Checked constructors (`try_from_str`, `try_from_bytes`, `TryFrom<&str | String | AsciiStr | AsciiString>`) and safe element methods (`first`, `last`, `set_first`, `set_last` when `MIN > 0`; `try_push`, `try_remove`, `try_pop`).
    - Zero-copy `serde::Deserialize` validating length `MIN..=MAX` and charset `<C, Rest>` before allocation via `DeserBorrowStr`.
  - Collapse `*Ascii` and `*RString` aliases in `src/aliases.rs` into one parameterized family:
    - `TinyAscii<C = AsciiChar, Rest = C>`
    - `SmallAscii<C = AsciiChar, Rest = C>`
    - `MediumAscii<C = AsciiChar, Rest = C>`
    - `LargeAscii<C = AsciiChar, Rest = C>`
    - `ConfinedAscii<const MIN: usize = ZERO, const MAX: usize = U64MAX, C = AsciiChar, Rest = C>`
    - `NonEmptyAscii<const MAX: usize = U64MAX, C = AsciiChar, Rest = C>`
  - Replace `rstr!` in `src/macros.rs` with `tiny_ascii!`, `small_ascii!`, `medium_ascii!`, and `confined_ascii!` validating charset membership at compile time via `astr!` and checking length bounds.
- **Verification**:
  - Consolidate `tests/rstring.rs` into `tests/ascii.rs`.
  - `cargo test --no-default-features` and `cargo test --all-features`.

---

### Task 3: `amplify` (`../amplify`) — Expose `amplify_str` in the Facade

- **`Cargo.toml`**:
  - Remove direct `ascii`, `stringly_conversions`, and `serde_str_helpers` dependencies; bump `collections-traits` and `confined`.
  - Add `amplify_str = { version = "0.2.0", default-features = false }` and wire features:
    - `alloc = ["amplify_str/alloc", ...]`
    - `std = ["alloc", "amplify_str/std", ...]`
    - `serde = ["amplify_str/serde", ...]`
    - `stringly_conversions = ["amplify_str/alloc"]` (or unconditional via `amplify_str::stringly_conversions`).
- **`src/lib.rs` & `src/macros.rs`**:
  - Add `pub extern crate amplify_str as str;` and `pub use amplify_str::ascii;`.
  - Re-export `amplify_str::{astr, stringly_conversions}` unconditionally, `amplify_str::ascii` macro under `alloc` (keeping a single unambiguous `s!` re-export between `collections::s` and `amplify_str::s`), and `amplify_str::serde_str_helpers` under `serde`.
- **Verification**:
  - `cargo test --no-default-features`
  - `cargo test --all-features`

---

### Task 4: `strict-encoding` (`../strict-encoding`) — Adopt via Updated `amplify` (or Direct)

- **`Cargo.toml`**:
  - **Preferred (via `amplify`)**: Bump `amplify` after Task 3 so `amplify::ascii::*` and `amplify::confined::*` provide all updated types.
  - *(Alternative direct path if decoupled from `amplify`)*: Depend on `amplify_ascii = "0.2"` + updated `confined`.
- **`rust/src/{lib.rs, error.rs, embedded.rs}`**:
  - Replace `InvalidRString` and external `ascii` error conversions in `DecodeError` with `AsciiError` / `ConfinedAsciiError`.
  - Implement `StrictType`, `StrictDumb`, `StrictSum`, `StrictEnum`, `StrictEncode`, and `StrictDecode` for all 25 `AsciiCharset` enums (`AsciiChar`, `AsciiPrintable`, and 23 subsets).
  - Merge the previously separate `Confined<AsciiString, MIN, MAX>` and `RString<C1, C, MIN, MAX>` implementations in `embedded.rs` into a single generic implementation on `Confined<AsciiString<C, Rest>, MIN, MAX>`.
- **Verification**:
  - `cargo test --all-features`
  - `cargo clippy --all-targets -- -D warnings`

---

### Task 5: `strict-types` (`../strict-types`) — Adopt via `amplify` & Regenerate Outdated STL

- **`Cargo.toml`**:
  - Bump `amplify` and `strict_encoding` (Tasks 3–4), importing charsets, `astr!`, and `ConfinedAscii` / `NonEmptyAscii` via `amplify::ascii::*` and `amplify::confined::*`.
- **`{src,staging/src}/{stl.rs, embedded.rs, ident.rs, writer.rs}`, `src/typelib/transpile.rs`**:
  - Update all charset names and variant match arms (`AsciiSym` → `AsciiChar`, `AlphaCaps` → `AlphaUpper`, `AlphaSmall` → `AlphaLower`, `HexDecCaps` → `HexUpper`, `HexDecSmall` → `HexLower`, `*Lodash` → `*Underscore`, plus `Hex` and `AlphaLowerNum`; variants `Zero..=Nine`, `A..=Z`, `a..=z`).
  - Update `Ident` validation and conversions in `ident.rs` to validate borrowed `&str` directly via `AsciiStr::<AlphaUnderscore, AlphaNumUnderscore>::try_from_str` (zero heap allocation) and map bounded identifier types to `NonEmptyAscii<100, AlphaUnderscore, AlphaNumUnderscore>`.
  - Replace `TypedWrite::register_rstring` with `TypedWrite::register_ascii`:
    - Emit `Ty::List(ty, sizing)` when `ty_first == ty_rest` (preventing `MIN = 0` subtraction underflow and representing homogeneous `AsciiString<C>` cleanly as a list).
    - Emit `Ty::Tuple((ty_first, Ty::List(ty_rest, min-1..max-1)))` when `ty_first != ty_rest`.
- **STL Regeneration (`stl/Std@0.1.0.{sty,stl,vesper}`, `StrictTypes.*`)**:
  - Regenerate the outdated `Std` and `StrictTypes` STL artifacts and update `LIB_ID_STD` / `LIB_ID_STRICT_TYPES` constants.
- **Verification**:
  - `cargo test --all-features` across the workspace and verify STL roundtrip tests pass.

---

### Task 6: General Downstream Crates — Direct `amplify_str` vs. Via `amplify`

#### Option A — Adopt `amplify_str` (or `amplify_ascii`) Directly

Use when the crate does not otherwise need `amplify`, or before `amplify` is bumped:

```toml
# Full string umbrella (`alloc` enabled by default; add `features = ["serde"]` as needed)
amplify_str = "0.2"

# Or minimal no-alloc ASCII slices & charsets only:
amplify_ascii = { version = "0.2", default-features = false }
```

```rust
use amplify_str::stringly_conversions::impl_try_from_stringly_standard;
use amplify_str::{AsciiPrintable, AsciiStr, AsciiString, HexLower, ascii, astr, s};

const PREFIX: AsciiStr<'static, HexLower> = astr!("deadbeef", HexLower);
let mut owned: AsciiString<HexLower> = ascii!("deadbeef", HexLower);
owned.push(HexLower::Zero);
let label = s!("prefix: {}", owned);
```

#### Option B — Adopt via `amplify` (Once Task 3 Lands)

Use when the crate already depends on `amplify`, `confined`, or `strict_types`:

```rust
use amplify::ascii::{AlphaNumUnderscore, AlphaUnderscore, AsciiStr, AsciiString, ascii, astr};
use amplify::confined::{NonEmptyAscii, TinyAscii, tiny_ascii};
use amplify::s;

const IDENT: AsciiStr<'static, AlphaUnderscore, AlphaNumUnderscore> =
    astr!("my_field_1", AlphaUnderscore, AlphaNumUnderscore);
let bounded: TinyAscii<AlphaUnderscore, AlphaNumUnderscore> =
    tiny_ascii!("my_field_1", AlphaUnderscore, AlphaNumUnderscore);
```
