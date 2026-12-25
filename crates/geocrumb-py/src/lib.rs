//! `geocrumb._geocrumb`: the PyO3 functions behind the Python package.
//!
//! Exact `float`, `int`, `bool` and `str` arguments go straight to the Rust core. Any other type
//! goes through the Python operations geohash2 1.1 is observed to apply to it (docs/spec/), so
//! numpy scalars, subclasses and iterables give the same results and errors.
#![forbid(unsafe_code)]

mod coordinate;
mod exact;
mod input;
mod precision;

use geocrumb_core::{self as core, encode_short, Axis, Bisector, SHORT_CHARS};
use pyo3::exceptions::{PyMemoryError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyString, PyTuple};

use coordinate::Coordinate;
use precision::{Length, Precision};

/// How many characters are produced between checks for a pending signal such as Ctrl-C.
const SIGNAL_INTERVAL: usize = 1 << 16;

/// Encode a position as a geohash.
///
/// latitude and longitude are in degrees; precision is the number of characters.
#[pyfunction]
#[pyo3(
    signature = (latitude, longitude, precision = Precision::Default),
    text_signature = "(latitude, longitude, precision=12)"
)]
fn encode<'py>(
    py: Python<'py>,
    latitude: &Bound<'py, PyAny>,
    longitude: &Bound<'py, PyAny>,
    precision: Precision<'py>,
) -> PyResult<Bound<'py, PyString>> {
    let mut length = precision.length()?;
    let (latitude, longitude) = (Coordinate::new(latitude), Coordinate::new(longitude));
    if let (Length::Known(chars), Some(lat), Some(lon)) =
        (&length, latitude.number(), longitude.number())
    {
        match *chars {
            n if n <= SHORT_CHARS => {
                return PyString::from_bytes(py, &encode_short(lat, lon)[..*chars])
            }
            n if n < SIGNAL_INTERVAL => {
                return Ok(PyString::new(py, &core::encode(lat, lon, *chars)))
            }
            _ => {}
        }
    }

    let mut cell = Bisector::default();
    let mut out = Vec::new();
    while length.wants_more(out.len())? {
        if out.len() % SIGNAL_INTERVAL == SIGNAL_INTERVAL - 1 {
            py.check_signals()?;
        }
        out.try_reserve(1).map_err(|_| PyMemoryError::new_err(()))?;
        out.push(cell.next_char(|axis, midpoint| match axis {
            Axis::Longitude => longitude.is_above(midpoint),
            Axis::Latitude => latitude.is_above(midpoint),
        })?);
    }
    PyString::from_bytes(py, &out)
}

/// Decode a geohash to a (latitude, longitude) pair of strings.
///
/// Each holds the digits the size of the cell supports, without trailing zeros.
#[pyfunction]
#[pyo3(signature = (geohash, *extra), text_signature = "(geohash)")]
fn decode<'py>(
    geohash: &Bound<'py, PyAny>,
    extra: &Bound<'py, PyTuple>,
) -> PyResult<Bound<'py, PyTuple>> {
    only_one("decode", extra)?;
    let py = geohash.py();
    match input::read(geohash)?.texts() {
        Some([latitude, longitude]) => (latitude.as_str(), longitude.as_str()).into_pyobject(py),
        // The error has underflowed to zero. geohash2 raises what math.log10(0.0) raises, whose
        // wording depends on the interpreter, so that call supplies the exception.
        None => Err(match py.import("math")?.call_method1("log10", (0.0,)) {
            Err(error) => error,
            Ok(_) => PyValueError::new_err("math domain error"),
        }),
    }
}

/// Decode a geohash to (latitude, longitude, latitude error, longitude error), as floats.
///
/// The position is the centre of the cell; the errors are half its height and half its width.
#[pyfunction]
#[pyo3(signature = (geohash, *extra), text_signature = "(geohash)")]
fn decode_exactly(
    geohash: &Bound<'_, PyAny>,
    extra: &Bound<'_, PyTuple>,
) -> PyResult<(f64, f64, f64, f64)> {
    only_one("decode_exactly", extra)?;
    let cell = input::read(geohash)?.cell();
    Ok((
        cell.latitude,
        cell.longitude,
        cell.latitude_error,
        cell.longitude_error,
    ))
}

/// PyO3's own check would say "1 positional arguments"; this has CPython's wording.
fn only_one(function: &str, extra: &Bound<'_, PyTuple>) -> PyResult<()> {
    match extra.len() {
        0 => Ok(()),
        more => Err(PyTypeError::new_err(format!(
            "{function}() takes 1 positional argument but {} were given",
            more + 1
        ))),
    }
}

#[pymodule]
fn _geocrumb(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(encode, m)?)?;
    m.add_function(wrap_pyfunction!(decode, m)?)?;
    m.add_function(wrap_pyfunction!(decode_exactly, m)?)?;
    Ok(())
}
