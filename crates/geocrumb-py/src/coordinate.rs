//! A latitude or longitude argument.

use pyo3::prelude::*;
use pyo3::types::{PyBool, PyFloat, PyInt};

use crate::exact;

pub(crate) enum Coordinate<'a, 'py> {
    /// Compares with every midpoint as the original object does.
    Number(f64),
    /// Compared by Python, once per bit.
    Object(&'a Bound<'py, PyAny>),
}

/// Above this magnitude an `int` may not convert to binary64 exactly.
const EXACT_INT: i64 = 1 << 53;

impl<'a, 'py> Coordinate<'a, 'py> {
    pub(crate) fn new(value: &'a Bound<'py, PyAny>) -> Self {
        if let Ok(float) = value.cast_exact::<PyFloat>() {
            return Self::Number(float.value());
        }
        if value.is_exact_instance_of::<PyInt>() || value.is_exact_instance_of::<PyBool>() {
            if let Ok(int) = value.extract::<i64>() {
                // Midpoints lie within 180, so any larger integer compares as the limit does.
                return Self::Number(int.clamp(-EXACT_INT, EXACT_INT) as f64);
            }
        }
        match exact::equivalent_float(value) {
            Some(number) => Self::Number(number),
            None => Self::Object(value),
        }
    }

    pub(crate) fn number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            Self::Object(_) => None,
        }
    }

    /// `coordinate > midpoint`, as Python evaluates it.
    pub(crate) fn is_above(&self, midpoint: f64) -> PyResult<bool> {
        match self {
            Self::Number(value) => Ok(*value > midpoint),
            Self::Object(value) => value.gt(midpoint),
        }
    }
}
