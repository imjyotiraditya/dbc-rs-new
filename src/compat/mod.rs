//! Bounded [`Vec`], [`String`], and [`BTreeMap`] from [`sigma_bounded`], wired to DBC compile-time limits.
//!
//! With **`heapless`**, [`BTreeMap`] wraps `heapless::LinearMap` (iteration follows insertion order, not sorted keys).

#[cfg(feature = "alloc")]
extern crate alloc;

pub use sigma_bounded::{BTreeMap, String, Vec};

use crate::{Error, MAX_NAME_SIZE, MAX_VALUE_DESCRIPTIONS, Result};

/// Maximum size for comment text (CM_ entries).
/// Not defined in DBC spec, using 256 as reasonable default.
pub const MAX_COMMENT_SIZE: usize = 256;

// ============================================================================
// Common Type Aliases
// ============================================================================

/// A name string with `MAX_NAME_SIZE` limit.
///
/// Used for identifiers like signal names, message names, node names, etc.
pub type Name = String<{ MAX_NAME_SIZE }>;

/// A comment string with `MAX_COMMENT_SIZE` limit.
///
/// Used for CM_ comment text (messages, signals, nodes, database).
pub type Comment = String<MAX_COMMENT_SIZE>;

/// A value description entry: `(numeric_value, description_string)`.
///
/// Used in VAL_ statements to map signal values to human-readable text.
pub type ValueDescEntry = (u64, Name);

/// A collection of value description entries.
pub type ValueDescEntries = Vec<ValueDescEntry, { MAX_VALUE_DESCRIPTIONS }>;

/// Validates and converts a string to a [`Name`] with `MAX_NAME_SIZE` limit.
#[inline]
pub fn validate_name<S: AsRef<str>>(name: S) -> Result<Name> {
    let name_str: &str = name.as_ref();

    if name_str.len() > MAX_NAME_SIZE {
        return Err(Error::expected(Error::MAX_NAME_SIZE_EXCEEDED));
    }

    String::try_from(name_str).map_err(|_| Error::expected(Error::MAX_NAME_SIZE_EXCEEDED))
}

/// Decodes `bytes` into a bounded [`String`], replacing invalid UTF-8 with the
/// Unicode replacement character (U+FFFD), like `std`'s `from_utf8_lossy` but
/// without allocating.
///
/// DBC files are sometimes Latin-1, not UTF-8: a `"°C"` unit carries the degree
/// sign as the lone byte `0xB0`, which is not valid UTF-8. Decoding lossily
/// keeps such a byte from failing the whole parse. Errors only if the result
/// exceeds the bound `N`.
pub fn string_from_utf8_lossy<const N: usize>(bytes: &[u8]) -> Result<String<N>> {
    // `utf8_chunks` is core's lossy decoder: each chunk is a valid-UTF-8 run
    // followed by the invalid bytes that ended it, which collapse to one U+FFFD.
    let mut out = String::<N>::new();
    for chunk in bytes.utf8_chunks() {
        append(&mut out, chunk.valid())?;
        if !chunk.invalid().is_empty() {
            append(&mut out, "\u{FFFD}")?;
        }
    }
    Ok(out)
}

/// Appends `s`, reporting a capacity overflow as a name-length error.
fn append<const N: usize>(out: &mut String<N>, s: &str) -> Result<()> {
    out.push_str(s).map_err(|_| Error::expected(Error::MAX_NAME_SIZE_EXCEEDED))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lossy_keeps_valid_utf8() {
        let s = string_from_utf8_lossy::<64>(b"km/h").unwrap();
        assert_eq!(s.as_str(), "km/h");
    }

    #[test]
    fn lossy_replaces_latin1_degree() {
        // Latin-1 "°C": degree sign is the lone byte 0xB0, invalid UTF-8.
        let s = string_from_utf8_lossy::<64>(&[0xB0, b'C']).unwrap();
        assert_eq!(s.as_str(), "\u{FFFD}C");
    }

    #[test]
    fn lossy_keeps_valid_multibyte() {
        // Proper UTF-8 "°C" (0xC2 0xB0) must survive unchanged.
        let s = string_from_utf8_lossy::<64>("°C".as_bytes()).unwrap();
        assert_eq!(s.as_str(), "°C");
    }

    #[test]
    fn lossy_errors_when_over_bound() {
        assert!(string_from_utf8_lossy::<2>(b"abc").is_err());
    }
}
