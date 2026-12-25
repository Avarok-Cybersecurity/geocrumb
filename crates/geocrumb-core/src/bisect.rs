//! The published geohash bisection in binary64, one character at a time, for any length.

use crate::alphabet::ALPHABET;
use crate::Cell;

/// Which coordinate a bit belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Longitude,
    Latitude,
}

#[derive(Clone, Copy, Debug)]
struct Span {
    lo: f64,
    hi: f64,
    error: f64,
}

impl Span {
    const fn new(limit: f64) -> Self {
        Self {
            lo: -limit,
            hi: limit,
            error: limit,
        }
    }

    fn centre(&self) -> f64 {
        (self.lo + self.hi) / 2.0
    }

    fn keep(&mut self, upper: bool) {
        let mid = self.centre();
        self.lo = if upper { mid } else { self.lo };
        self.hi = if upper { self.hi } else { mid };
        self.error /= 2.0;
    }
}

/// The interval of each axis, and the axis the next bit belongs to (longitude goes first).
#[derive(Clone, Copy, Debug)]
pub struct Bisector {
    longitude: Span,
    latitude: Span,
    next: Axis,
}

impl Default for Bisector {
    fn default() -> Self {
        Self {
            longitude: Span::new(180.0),
            latitude: Span::new(90.0),
            next: Axis::Longitude,
        }
    }
}

impl Bisector {
    fn turn(&mut self) -> (Axis, &mut Span) {
        let axis = self.next;
        match axis {
            Axis::Longitude => {
                self.next = Axis::Latitude;
                (axis, &mut self.longitude)
            }
            Axis::Latitude => {
                self.next = Axis::Longitude;
                (axis, &mut self.latitude)
            }
        }
    }

    /// Produces the next character. `above(axis, midpoint)` says whether that axis's coordinate
    /// is strictly greater than the midpoint; it is called once per bit, in bit order.
    pub fn next_char<E>(
        &mut self,
        mut above: impl FnMut(Axis, f64) -> Result<bool, E>,
    ) -> Result<u8, E> {
        let mut value = 0;
        for _ in 0..5 {
            let (axis, span) = self.turn();
            let upper = above(axis, span.centre())?;
            span.keep(upper);
            value = (value << 1) | usize::from(upper);
        }
        Ok(ALPHABET[value])
    }

    /// Narrows the cell by one character, given as its value 0..=31.
    pub(crate) fn narrow(&mut self, value: u8) {
        for shift in (0..5).rev() {
            self.turn().1.keep((value >> shift) & 1 == 1);
        }
    }

    pub(crate) fn cell(&self) -> Cell {
        Cell {
            latitude: self.latitude.centre(),
            longitude: self.longitude.centre(),
            latitude_error: self.latitude.error,
            longitude_error: self.longitude.error,
        }
    }
}
