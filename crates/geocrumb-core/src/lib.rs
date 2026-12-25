//! Geohash encoding, decoding and decimal text, with the numeric behaviour of the Python package
//! geohash2 1.1 as specified in `docs/spec/`.
//!
//! Geohashes of up to [`SHORT_CHARS`] characters take an integer path: each coordinate is turned
//! into a cell index in one step and the two indices are interleaved. Longer ones walk the
//! published bisection in binary64. Both give the same answer where both apply.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod alphabet;
mod bisect;
mod hash;
mod morton;
mod short;
mod text;

pub use alphabet::{value_of, ALPHABET};
pub use bisect::{Axis, Bisector};
pub use hash::{encode, Hash};
pub use short::{encode_short, SHORT_CHARS};
pub use text::Text;

/// The centre of a geohash cell and the distance from it to the cell's edges, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub latitude: f64,
    pub longitude: f64,
    pub latitude_error: f64,
    pub longitude_error: f64,
}
