use pyo3::exceptions::{PyOverflowError, PyValueError, PyZeroDivisionError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyType};

use crate::macros::tuple_like;
use crate::{
    DEFAULT_PRECISION, EvaluationError, Spring, SpringState, SpringTuning, UNIT_PRECISION,
};

impl From<EvaluationError> for PyErr {
    fn from(error: EvaluationError) -> Self {
        match error {
            EvaluationError::ExpOverflow => PyOverflowError::new_err(error.to_string()),
            EvaluationError::InfiniteAngle => PyValueError::new_err(error.to_string()),
            EvaluationError::ZeroSpeed => PyZeroDivisionError::new_err(error.to_string()),
        }
    }
}

tuple_like!(SpringState, StateArg, position, velocity);
tuple_like!(SpringTuning, TuningArg, damping, speed);

#[pymethods]
impl Spring {
    #[new]
    #[pyo3(signature = (position=0.0, tuning=None, precision=DEFAULT_PRECISION))]
    fn py_new(position: f64, tuning: Option<TuningArg>, precision: f64) -> PyResult<Self> {
        let tuning = tuning.map(|tuning| tuning.0).unwrap_or_default();
        return Ok(Self::new(position, tuning).with_precision(checked_precision(precision)?));
    }

    /// A spring for values between 0 and 1, such as opacity or progress, with a
    /// finer default precision. The value may still overshoot past either end
    #[classmethod]
    #[pyo3(name = "unit", signature = (position=0.0, tuning=None, precision=UNIT_PRECISION))]
    fn py_unit<'py>(
        cls: &Bound<'py, PyType>,
        position: f64,
        tuning: Option<Bound<'py, PyAny>>,
        precision: f64,
    ) -> PyResult<Bound<'py, PyAny>> {
        // Calling the class builds subclasses too
        cls.call1((position, tuning, precision))
    }

    /// Where the spring is heading. Changing it keeps the last rebase
    #[getter(target)]
    fn py_target(&self) -> f64 {
        self.target
    }

    #[setter(target)]
    fn set_target(&mut self, value: f64) {
        self.target = value;
    }

    /// How the spring moves. Also accepts a (damping, speed) tuple
    #[getter(tuning)]
    fn py_tuning(&self) -> SpringTuning {
        self.tuning
    }

    #[setter(tuning)]
    fn set_tuning(&mut self, value: TuningArg) {
        self.tuning = value.0;
    }

    /// How close to the target, in units, counts as at rest. Speed must also
    /// be below twice this, in units a second
    #[getter(precision)]
    fn py_precision(&self) -> f64 {
        self.precision
    }

    #[setter(precision)]
    fn set_precision(&mut self, value: f64) -> PyResult<()> {
        self.precision = checked_precision(value)?;
        return Ok(());
    }

    /// Sample the spring at a time in seconds since its last rebase
    #[pyo3(name = "evaluate")]
    fn py_evaluate(&self, elapsed: f64) -> PyResult<SpringState> {
        Ok(self.evaluate(elapsed)?)
    }

    /// The position alone at a time in seconds since the last rebase. Faster
    /// than evaluate when the velocity is not needed
    #[pyo3(name = "position_at")]
    fn py_position_at(&self, elapsed: f64) -> PyResult<f64> {
        Ok(self.evaluate(elapsed)?.position)
    }

    /// Restart elapsed time from this position and velocity
    #[pyo3(name = "rebase")]
    fn py_rebase(&mut self, state: StateArg) {
        self.rebase(state.0);
    }

    /// Check the distance to the target and speed at the sampled state
    #[pyo3(name = "at_rest")]
    fn py_at_rest(&self, state: StateArg) -> bool {
        self.at_rest(state.0)
    }

    /// Seconds after the last rebase from which the spring stays at rest
    #[pyo3(name = "approximate_duration")]
    fn py_approximate_duration(&self) -> f64 {
        self.approximate_duration()
    }

    // Use the original Python class's state layout for pickle and copy
    fn __getstate__<'py>(slf: &Bound<'py, Self>) -> PyResult<Bound<'py, PyDict>> {
        let spring = *slf.try_borrow()?;
        let state = slf.getattr("__dict__")?.cast_into::<PyDict>()?.copy()?;
        state.set_item("target", spring.target)?;
        state.set_item("tuning", spring.tuning)?;
        state.set_item("_start", spring.start)?;
        state.set_item("precision", spring.precision)?;
        return Ok(state);
    }

    fn __setstate__(slf: &Bound<'_, Self>, state: &Bound<'_, PyDict>) -> PyResult<()> {
        let state = state.copy()?;
        let target = state.call_method1("pop", ("target",))?.extract()?;
        let tuning = state.call_method1("pop", ("tuning",))?.extract()?;
        let start = state.call_method1("pop", ("_start",))?.extract()?;
        // States pickled before precision existed use the default
        let precision = state
            .call_method1("pop", ("precision", DEFAULT_PRECISION))?
            .extract()?;
        let mut spring = Self::py_new(target, Some(tuning), precision)?;
        spring.py_rebase(start);
        slf.getattr("__dict__")?
            .cast_into::<PyDict>()?
            .update(state.as_mapping())?;
        *slf.try_borrow_mut()? = spring;
        return Ok(());
    }
}

fn checked_precision(precision: f64) -> PyResult<f64> {
    if precision.is_nan() || precision <= 0.0 {
        return Err(PyValueError::new_err(format!(
            "precision must be positive, not {precision}"
        )));
    }
    return Ok(precision);
}

/// A damped spring solved in closed form, so it can be read or retargeted at
/// any time
#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("DEFAULT_PRECISION", DEFAULT_PRECISION)?;
    module.add("UNIT_PRECISION", UNIT_PRECISION)?;
    module.add_class::<SpringState>()?;
    module.add_class::<SpringTuning>()?;
    module.add_class::<Spring>()?;
    return Ok(());
}
