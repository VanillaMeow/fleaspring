//! Macros for the Python bindings

/// Make a two-float value class behave like a named tuple, so callers can
/// unpack, index, and compare it with plain tuples. `$arg` is the argument type
/// that accepts either the class itself or any pair of floats
///
/// Expects `pyo3::prelude::*` in scope where it is used
macro_rules! tuple_like {
    ($ty:ident, $arg:ident, $first:ident, $second:ident) => {
        struct $arg($ty);

        impl<'a, 'py> FromPyObject<'a, 'py> for $arg {
            type Error = PyErr;

            fn extract(obj: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
                // The native class skips tuple unpacking and float conversion
                if let Ok(value) = obj.cast::<$ty>() {
                    return Ok(Self(*value.get()));
                }

                let ($first, $second) = obj.extract()?;
                return Ok(Self($ty { $first, $second }));
            }
        }

        #[pymethods]
        impl $ty {
            #[new]
            #[pyo3(signature = ($first, $second))]
            fn py_new($first: f64, $second: f64) -> Self {
                Self { $first, $second }
            }

            #[classattr]
            fn __match_args__() -> (&'static str, &'static str) {
                (stringify!($first), stringify!($second))
            }

            #[classattr]
            fn _fields() -> (&'static str, &'static str) {
                (stringify!($first), stringify!($second))
            }

            fn as_tuple<'py>(
                &self,
                py: Python<'py>,
            ) -> PyResult<Bound<'py, ::pyo3::types::PyTuple>> {
                ::pyo3::types::PyTuple::new(py, [self.$first, self.$second])
            }

            fn __len__(&self) -> usize {
                2
            }

            fn __getitem__<'py>(&self, index: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
                self.as_tuple(index.py())?.as_any().get_item(index)
            }

            fn __iter__<'py>(
                &self,
                py: Python<'py>,
            ) -> PyResult<Bound<'py, ::pyo3::types::PyIterator>> {
                self.as_tuple(py)?.as_any().try_iter()
            }

            fn __hash__(&self, py: Python<'_>) -> PyResult<isize> {
                self.as_tuple(py)?.hash()
            }

            fn __richcmp__<'py>(
                &self,
                other: &Bound<'py, PyAny>,
                op: ::pyo3::pyclass::CompareOp,
            ) -> PyResult<Bound<'py, PyAny>> {
                self.as_tuple(other.py())?.rich_compare(other, op)
            }

            fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
                let first = self.$first.into_pyobject(py)?.repr()?;
                let second = self.$second.into_pyobject(py)?.repr()?;
                return Ok(format!(
                    concat!(
                        stringify!($ty),
                        "(",
                        stringify!($first),
                        "={}, ",
                        stringify!($second),
                        "={})"
                    ),
                    first, second
                ));
            }

            fn __getnewargs__(&self) -> (f64, f64) {
                (self.$first, self.$second)
            }
        }
    };
}

pub(crate) use tuple_like;
