//! The decimal text of a cell centre: as many digits as the cell's size supports, correctly
//! rounded from the exact value, with trailing zeros removed.

use alloc::format;
use alloc::string::String;

/// "-180." and six decimals.
const INLINE: usize = 11;

/// One coordinate as text. The common case needs no heap allocation.
#[derive(Clone, Debug)]
pub struct Text(Repr);

#[derive(Clone, Debug)]
enum Repr {
    Inline { bytes: [u8; INLINE], len: usize },
    Heap(String),
}

/// How many decimals a centre is given when its error is `90 * 2^-halvings` degrees: one fewer
/// than the order of magnitude of the error, and never negative. The products here stay further
/// than 0.0008 from a half, so the rounding is certain (docs/spec/04-decode-strings.md).
pub(crate) fn decimals(halvings: i32) -> usize {
    const LOG10_90: f64 = 1.954_242_509_439_325;
    let magnitude = f64::from(halvings) * core::f64::consts::LOG10_2 - LOG10_90;
    ((magnitude + 0.5) as usize).saturating_sub(1)
}

impl Text {
    pub fn as_str(&self) -> &str {
        match &self.0 {
            Repr::Inline { bytes, len } => {
                core::str::from_utf8(&bytes[..*len]).expect("only ASCII is written")
            }
            Repr::Heap(text) => text,
        }
    }

    /// `numerator / 2^bits`, rounded half to even at `decimals` digits. For cells of up to 30
    /// bits per axis: at most 6 decimals, and `numerator` below 2^38.
    pub(crate) fn from_fraction(numerator: i64, bits: u32, decimals: usize) -> Self {
        let scale = 10u64.pow(decimals as u32);
        let scaled = numerator.unsigned_abs() * scale;
        let floor = scaled >> bits;
        let doubled_rest = (scaled - (floor << bits)) << 1;
        let one = 1u64 << bits;
        let up = doubled_rest > one || (doubled_rest == one && floor & 1 == 1);
        let rounded = floor + u64::from(up);

        // Written backwards from the end, then moved to the front.
        let mut bytes = [0; INLINE];
        let mut start = INLINE;
        let mut push = |byte: u8| {
            start -= 1;
            bytes[start] = byte;
        };
        let mut fraction = rounded % scale;
        let mut whole = rounded / scale;
        let mut kept = decimals;
        while kept > 0 && fraction % 10 == 0 {
            fraction /= 10;
            kept -= 1;
        }
        for _ in 0..kept {
            push(b'0' + (fraction % 10) as u8);
            fraction /= 10;
        }
        if decimals > 0 {
            push(b'.');
        }
        loop {
            push(b'0' + (whole % 10) as u8);
            whole /= 10;
            if whole == 0 {
                break;
            }
        }
        if numerator < 0 {
            push(b'-');
        }
        bytes.copy_within(start.., 0);
        Self(Repr::Inline {
            bytes,
            len: INLINE - start,
        })
    }

    /// The exact value of `centre`, rounded to `decimals` digits.
    pub(crate) fn from_float(centre: f64, decimals: usize) -> Self {
        let mut text = format!("{centre:.decimals$}");
        if decimals > 0 {
            text.truncate(text.trim_end_matches('0').len());
        }
        Self(Repr::Heap(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals_match_the_recorded_table() {
        let table = include_str!("../../../docs/spec/decimals-by-error-level.tsv");
        let mut rows = 0;
        for line in table.lines().skip(1) {
            let mut fields = line.split('\t');
            let halvings: i32 = fields.next().unwrap().parse().unwrap();
            let expected = fields.nth(1).unwrap();
            if expected == "ValueError" {
                continue;
            }
            assert_eq!(decimals(halvings), expected.parse().unwrap(), "{halvings}");
            rows += 1;
        }
        assert_eq!(rows, 1082);
        assert_eq!(decimals(-1), 0);
    }

    #[test]
    fn ties_go_to_even_and_zeros_are_trimmed_after_the_point() {
        for (numerator, bits, decimals, expected) in [
            (45, 1, 0, "22"),
            (135, 1, 0, "68"),
            (-45, 1, 0, "-22"),
            (-1, 4, 0, "-0"),
            (-70, 0, 0, "-70"),
            (90, 0, 6, "90."),
            (-1, 24, 6, "-0."),
            (213, 2, 1, "53.2"),
            (1, 4, 3, "0.062"),
            (-180, 0, 6, "-180."),
        ] {
            assert_eq!(
                Text::from_fraction(numerator, bits, decimals).as_str(),
                expected
            );
        }
    }
}
