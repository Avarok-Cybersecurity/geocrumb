//! The `geohash` argument of the decoders: a string, or any iterable of its characters.

use geocrumb_core::{Hash, ALPHABET};
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyString};

pub(crate) fn read(geohash: &Bound<'_, PyAny>) -> PyResult<Hash> {
    if let Ok(text) = geohash.cast_exact::<PyString>() {
        // A string with a lone surrogate has no UTF-8 form; it is reported below.
        if let Some(hash) = text
            .to_str()
            .ok()
            .and_then(|text| Hash::parse(text.as_bytes()))
        {
            return Ok(hash);
        }
    }
    read_items(geohash)
}

/// Pulls one item at a time and looks it up in a dict, so that equality, hashing and every
/// error (`KeyError` with the item itself, "not iterable", "unhashable") are Python's own.
fn read_items(geohash: &Bound<'_, PyAny>) -> PyResult<Hash> {
    let values = character_values(geohash.py())?;
    let mut hash = Vec::new();
    for item in geohash.try_iter()? {
        hash.push(values.get_item(item?)?.extract()?);
    }
    Ok(Hash::from_values(hash))
}

fn character_values(py: Python<'_>) -> PyResult<&Bound<'_, PyAny>> {
    static VALUES: PyOnceLock<Py<PyDict>> = PyOnceLock::new();
    let dict = VALUES.get_or_try_init(py, || {
        let dict = PyDict::new(py);
        for (value, &byte) in ALPHABET.iter().enumerate() {
            dict.set_item(char::from(byte), value)?;
        }
        Ok::<_, PyErr>(dict.unbind())
    })?;
    Ok(dict.bind(py).as_any())
}
