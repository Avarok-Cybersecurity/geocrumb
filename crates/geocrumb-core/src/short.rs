//! Geohashes of up to 12 characters, whose 30 bits per axis make every cell edge and centre an
//! exact binary64 number and every decimal an exact 64-bit integer division.

use crate::alphabet::{ALPHABET, INVALID, VALUES};
use crate::morton::{compact, spread};
use crate::text::{decimals, Text};
use crate::Cell;

/// The longest geohash the integer path handles; also geohash2's default precision.
pub const SHORT_CHARS: usize = 12;

const AXIS_BITS: u32 = 30;
const CODE_BITS: u32 = 2 * AXIS_BITS;
const LAST_INDEX: i64 = (1 << AXIS_BITS) - 1;

/// 2^-n for n below 1023.
const fn pow2_neg(n: u32) -> f64 {
    f64::from_bits((1023 - n as u64) << 52)
}

/// The index of the cell whose half-open range (lower, upper] holds `value`, clamped to the
/// axis. NaN gives 0, as a value that is never greater than a midpoint does.
fn quantise(value: f64, limit: f64) -> u32 {
    let step = 2.0 * limit * pow2_neg(AXIS_BITS);
    let edge = |index: i64| index as f64 * step - limit; // exact: index * limit fits 53 bits
    let near = (((value + limit) / step) as i64).clamp(0, LAST_INDEX);
    // `value + limit` rounds, so the estimate can be one cell off; the exact edges settle it.
    let index = near - i64::from(value <= edge(near)) + i64::from(value > edge(near + 1));
    index.clamp(0, LAST_INDEX) as u32
}

/// The first 12 characters of the geohash of a position. A shorter geohash is a prefix of it.
pub fn encode_short(latitude: f64, longitude: f64) -> [u8; SHORT_CHARS] {
    let code = (spread(quantise(longitude, 180.0)) << 1) | spread(quantise(latitude, 90.0));
    core::array::from_fn(|i| ALPHABET[(code >> (CODE_BITS - 5 - 5 * i as u32)) as usize & 31])
}

/// A geohash of up to 12 characters as its bits, left-aligned in [`CODE_BITS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Short {
    code: u64,
    chars: u32,
}

/// One axis of a short geohash: the cell index and how many bits it has.
struct Part {
    index: u32,
    bits: u32,
    limit: u32,
}

impl Short {
    /// `None` when a byte is not in the alphabet. `bytes` holds at most 12 of them.
    pub(crate) fn parse(bytes: &[u8]) -> Option<Self> {
        let mut seen = 0;
        let code = bytes.iter().fold(0u64, |code, &byte| {
            let value = VALUES[usize::from(byte)];
            seen |= value;
            (code << 5) | u64::from(value & 31)
        });
        (seen != INVALID).then(|| Self::align(code, bytes.len()))
    }

    pub(crate) fn from_values(values: &[u8]) -> Self {
        let code = values
            .iter()
            .fold(0, |code, &v| (code << 5) | u64::from(v & 31));
        Self::align(code, values.len())
    }

    fn align(code: u64, chars: usize) -> Self {
        debug_assert!(chars <= SHORT_CHARS);
        let chars = chars as u32;
        Self {
            code: code << (CODE_BITS - 5 * chars),
            chars,
        }
    }

    /// Latitude, then longitude.
    fn parts(&self) -> [Part; 2] {
        let total = 5 * self.chars;
        let part = |aligned: u64, bits: u32, limit: u32| Part {
            index: compact(aligned) >> (AXIS_BITS - bits),
            bits,
            limit,
        };
        [
            part(self.code, total / 2, 90),
            part(self.code >> 1, total.div_ceil(2), 180),
        ]
    }

    pub(crate) fn cell(&self) -> Cell {
        let [latitude, longitude] = self.parts();
        Cell {
            latitude: latitude.centre(),
            longitude: longitude.centre(),
            latitude_error: latitude.error(),
            longitude_error: longitude.error(),
        }
    }

    pub(crate) fn texts(&self) -> [Text; 2] {
        self.parts().map(|part| part.text())
    }
}

impl Part {
    fn error(&self) -> f64 {
        f64::from(self.limit) * pow2_neg(self.bits)
    }

    fn centre(&self) -> f64 {
        (2 * u64::from(self.index) + 1) as f64 * self.error() - f64::from(self.limit)
    }

    /// The centre is `(2 * index + 1) * limit / 2^bits - limit`, a fraction over `2^bits`.
    fn text(&self) -> Text {
        let limit = i64::from(self.limit);
        let numerator = (2 * i64::from(self.index) + 1) * limit - (limit << self.bits);
        let halvings = if self.limit == 180 {
            self.bits as i32 - 1
        } else {
            self.bits as i32
        };
        Text::from_fraction(numerator, self.bits, decimals(halvings))
    }
}
