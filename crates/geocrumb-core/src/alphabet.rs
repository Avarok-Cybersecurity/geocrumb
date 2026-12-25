//! The 32-character geohash alphabet and its inverse.

/// The published geohash alphabet: the digits and the lower-case letters without a, i, l and o.
pub const ALPHABET: [u8; 32] = *b"0123456789bcdefghjkmnpqrstuvwxyz";

/// Marks a byte that is not in the alphabet; every real value is below 32.
pub(crate) const INVALID: u8 = 0xff;

pub(crate) const VALUES: [u8; 256] = {
    let mut table = [INVALID; 256];
    let mut value = 0;
    while value < ALPHABET.len() {
        table[ALPHABET[value] as usize] = value as u8;
        value += 1;
    }
    table
};

/// The value 0..=31 of a geohash character, or `None` when it is not in the alphabet.
pub fn value_of(byte: u8) -> Option<u8> {
    match VALUES[usize::from(byte)] {
        INVALID => None,
        value => Some(value),
    }
}
