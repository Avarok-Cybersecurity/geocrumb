//! The `precision` argument of `encode`: how many characters to produce.

use std::convert::Infallible;

use geocrumb_core::SHORT_CHARS;
use pyo3::exceptions::PyOverflowError;
use pyo3::prelude::*;
use pyo3::types::{PyFloat, PyInt};
use pyo3::Borrowed;

pub(crate) enum Precision<'py> {
    /// Not passed: 12, as the signature says.
    Default,
    Given(Bound<'py, PyAny>),
}

impl<'a, 'py> FromPyObject<'a, 'py> for Precision<'py> {
    type Error = Infallible;

    fn extract(value: Borrowed<'a, 'py, PyAny>) -> Result<Self, Infallible> {
        Ok(Self::Given(value.to_owned()))
    }
}

pub(crate) enum Length<'py> {
    Known(usize),
    /// Python decides, before each character, whether the count is still below the precision.
    Asked(Bound<'py, PyAny>),
}

impl<'py> Precision<'py> {
    pub(crate) fn length(self) -> PyResult<Length<'py>> {
        let value = match self {
            Self::Default => return Ok(Length::Known(SHORT_CHARS)),
            Self::Given(value) => value,
        };
        if value.is_exact_instance_of::<PyInt>() {
            if let Ok(chars) = value.extract::<i64>() {
                return Ok(Length::Known(usize::try_from(chars.max(0))?));
            }
        }
        if let Ok(float) = value.cast_exact::<PyFloat>() {
            let chars = float.value();
            if chars == f64::INFINITY {
                return Err(endless());
            }
            // Rounds up; negative numbers and NaN become 0.
            return Ok(Length::Known(chars.ceil() as usize));
        }
        Ok(Length::Asked(value))
    }
}

impl Length<'_> {
    pub(crate) fn wants_more(&mut self, produced: usize) -> PyResult<bool> {
        match self {
            Self::Known(chars) => Ok(produced < *chars),
            Self::Asked(precision) => {
                // An infinite Decimal would never end. Any finite length passes this once.
                if produced == SHORT_CHARS && precision.eq(f64::INFINITY)? {
                    return Err(endless());
                }
                produced.into_pyobject(precision.py())?.lt(&*precision)
            }
        }
    }
}

/// geohash2 never returns for an infinite precision; geocrumb refuses it (docs/COMPAT.md).
fn endless() -> PyErr {
    PyOverflowError::new_err("precision must be finite")
}
