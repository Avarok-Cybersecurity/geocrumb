//! Encoding and decoding at any length: the integer path up to 12 characters, bisection beyond.

use alloc::string::String;
use alloc::vec::Vec;
use core::convert::Infallible;

use crate::alphabet::value_of;
use crate::bisect::{Axis, Bisector};
use crate::short::{encode_short, Short, SHORT_CHARS};
use crate::text::{decimals, Text};
use crate::Cell;

/// The geohash of a position, `chars` characters long. A coordinate outside the globe behaves as
/// the nearest edge and NaN as the lowest one.
pub fn encode(latitude: f64, longitude: f64, chars: usize) -> String {
    let mut out = String::with_capacity(chars);
    if chars <= SHORT_CHARS {
        out.extend(
            encode_short(latitude, longitude)[..chars]
                .iter()
                .map(|&b| char::from(b)),
        );
        return out;
    }
    let mut cell = Bisector::default();
    for _ in 0..chars {
        let next = cell.next_char(|axis, mid| {
            Ok::<_, Infallible>(match axis {
                Axis::Longitude => longitude > mid,
                Axis::Latitude => latitude > mid,
            })
        });
        match next {
            Ok(byte) => out.push(char::from(byte)),
            Err(never) => match never {},
        }
    }
    out
}

/// A geohash whose characters have been checked against the alphabet.
#[derive(Clone, Debug)]
pub struct Hash(Repr);

#[derive(Clone, Debug)]
enum Repr {
    Short(Short),
    Long(Vec<u8>),
}

impl Hash {
    /// `None` when a byte is not one of the 32 lower-case alphabet characters.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        if bytes.len() <= SHORT_CHARS {
            return Short::parse(bytes).map(|short| Self(Repr::Short(short)));
        }
        let values = bytes
            .iter()
            .map(|&byte| value_of(byte))
            .collect::<Option<_>>()?;
        Some(Self(Repr::Long(values)))
    }

    /// From character values, each 0..=31 (higher bits are ignored).
    pub fn from_values(values: Vec<u8>) -> Self {
        Self(if values.len() <= SHORT_CHARS {
            Repr::Short(Short::from_values(&values))
        } else {
            Repr::Long(values)
        })
    }

    pub fn cell(&self) -> Cell {
        match &self.0 {
            Repr::Short(short) => short.cell(),
            Repr::Long(values) => long_cell(values),
        }
    }

    /// Latitude and longitude as text, or `None` when the cell is so small that its error is
    /// zero in binary64 (from 433 characters on), which leaves no number of decimals to choose.
    pub fn texts(&self) -> Option<[Text; 2]> {
        let values = match &self.0 {
            Repr::Short(short) => return Some(short.texts()),
            Repr::Long(values) => values,
        };
        let cell = long_cell(values);
        if cell.latitude_error == 0.0 || cell.longitude_error == 0.0 {
            return None;
        }
        let bits = 5 * values.len() as i32; // a non-zero error bounds the length to 432
        Some([
            Text::from_float(cell.latitude, decimals(bits / 2)),
            Text::from_float(cell.longitude, decimals((bits + 1) / 2 - 1)),
        ])
    }
}

fn long_cell(values: &[u8]) -> Cell {
    let mut bisector = Bisector::default();
    for &value in values {
        bisector.narrow(value);
    }
    bisector.cell()
}
