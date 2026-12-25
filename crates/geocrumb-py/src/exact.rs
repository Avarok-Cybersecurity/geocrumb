//! Coordinates of three well-known types that compare with a float by exact value, reduced to a
//! float that compares with every float midpoint in the same way.

use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyType};

struct Known {
    module: &'static str,
    name: &'static str,
    class: PyOnceLock<Py<PyType>>,
}

impl Known {
    const fn new(module: &'static str, name: &'static str) -> Self {
        Self {
            module,
            name,
            class: PyOnceLock::new(),
        }
    }

    fn is(&self, class: &Bound<'_, PyType>) -> bool {
        let py = class.py();
        match self.class.get(py) {
            Some(known) => known.is(class),
            None => self.find(py).is_some_and(|found| {
                let matches = found.is(class);
                let _already_set = self.class.set(py, found.unbind());
                matches
            }),
        }
    }

    /// Looks only at modules already imported: an instance exists, so its module is one.
    fn find<'py>(&self, py: Python<'py>) -> Option<Bound<'py, PyType>> {
        let modules = py
            .import("sys")
            .ok()?
            .getattr("modules")
            .ok()?
            .cast_into::<PyDict>()
            .ok()?;
        let module = modules.get_item(self.module).ok()??;
        module.getattr(self.name).ok()?.cast_into().ok()
    }
}

static KNOWN: [Known; 3] = [
    Known::new("numpy", "float64"),
    Known::new("decimal", "Decimal"),
    Known::new("fractions", "Fraction"),
];

/// For a finite `value` that rounds to the float `near`: when it lies above `near`, it is greater
/// than exactly the floats that the next float up is greater than; otherwise than those `near` is.
///
/// `None` leaves the value to Python's comparison: other types, non-finite values, and values
/// whose conversion or comparison raises, so that errors come at the bit geohash2 raises them.
pub(crate) fn equivalent_float(value: &Bound<'_, PyAny>) -> Option<f64> {
    let class = value.get_type();
    if !KNOWN.iter().any(|known| known.is(&class)) {
        return None;
    }
    let near = value
        .extract::<f64>()
        .ok()
        .filter(|near| near.is_finite())?;
    Some(if value.gt(near).ok()? {
        near.next_up()
    } else {
        near
    })
}
