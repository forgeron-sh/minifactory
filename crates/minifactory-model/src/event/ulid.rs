//! ULIDs (<https://github.com/ulid/spec>): 48 bits of milliseconds and 80 random bits, in
//! 26 characters of Crockford's base 32, so the ids of a day sort by time.
//!
//! The model builds and parses them; where the random bits come from is the caller's.

use std::fmt;

use thiserror::Error;

const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const RANDOM_BITS: u32 = 80;
const RANDOM_MASK: u128 = (1 << RANDOM_BITS) - 1;
const TIME_MASK: u64 = (1 << 48) - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ulid(u128);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UlidError {
    #[error("it has {0} characters, not 26")]
    Length(usize),
    #[error("{0:?} is not a character of Crockford's base 32")]
    Character(char),
    #[error("it is past the largest ULID")]
    Overflow,
}

impl Ulid {
    /// The ULID of `ms` with `random`; bits beyond 48 and 80 are dropped.
    pub const fn from_parts(ms: u64, random: u128) -> Self {
        Self((((ms & TIME_MASK) as u128) << RANDOM_BITS) | (random & RANDOM_MASK))
    }

    pub const fn ms(self) -> u64 {
        (self.0 >> RANDOM_BITS) as u64
    }

    /// Reads a ULID, in either case.
    pub fn parse(text: &str) -> Result<Self, UlidError> {
        if text.len() != 26 {
            return Err(UlidError::Length(text.chars().count()));
        }
        let mut value: u128 = 0;
        for (index, character) in text.chars().enumerate() {
            let upper = character.to_ascii_uppercase();
            let digit = ALPHABET
                .iter()
                .position(|known| char::from(*known) == upper)
                .ok_or(UlidError::Character(character))?;
            // The first character carries 3 bits only: 26 * 5 = 130 > 128.
            if index == 0 && digit > 7 {
                return Err(UlidError::Overflow);
            }
            value = (value << 5) | digit as u128;
        }
        Ok(Self(value))
    }
}

impl fmt::Display for Ulid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = String::with_capacity(26);
        for index in (0..26).rev() {
            let digit = (self.0 >> (index * 5)) & 0x1f;
            let character = ALPHABET.get(digit as usize).copied().unwrap_or(b'0');
            text.push(char::from(character));
        }
        f.write_str(&text)
    }
}
