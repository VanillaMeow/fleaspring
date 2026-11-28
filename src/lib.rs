//! Closed-form motion of a damped spring between rebases
//!
//! ```
//! use fleaspring::{Spring, SpringTuning};
//!
//! let mut spring = Spring::new(0.0, SpringTuning { damping: 1.1, speed: 18.0 });
//! spring.target = 100.0;
//! let moving = spring.evaluate(0.15)?;
//! assert!(!spring.at_rest(moving));
//! spring.rebase(moving);
//! spring.target = 0.0;
//! let rebased = spring.evaluate(0.0)?;
//! assert!((rebased.position - moving.position).abs() < 1e-12);
//! assert!((rebased.velocity - moving.velocity).abs() < 1e-12);
//! assert!(spring.at_rest(spring.evaluate(2.0)?));
//!
//! // Never early: the spring is at rest from this time on
//! let duration = spring.approximate_duration();
//! assert!(spring.at_rest(spring.evaluate(duration)?));
//! # Ok::<(), fleaspring::EvaluationError>(())
//! ```
//!
//! [`Spring::new`] suits values measured in pixels or similar units. For
//! values that move between 0 and 1, such as opacity or progress, use
//! [`Spring::unit`], which settles to a much finer precision.

#[cfg(feature = "python")]
mod macros;
mod math_helper;
#[cfg(feature = "python")]
mod python;
#[cfg(test)]
mod tests;

use std::fmt;

use math_helper::{envelope_time, exp, linear_envelope_time, two_exponential_time};

/// Default precision for [`Spring::new`], suited to values in pixels
pub const DEFAULT_PRECISION: f64 = 0.5;

/// Default precision for [`Spring::unit`], suited to values between 0 and 1.
/// Finer than one step of 8-bit alpha
pub const UNIT_PRECISION: f64 = 0.001;

/// At rest, speed must also be below this many units of precision per second
const REST_SPEED_RATIO: f64 = 2.0;

/// [`Spring::approximate_duration`] aims slightly inside the precision, so
/// rounding in [`Spring::evaluate`] cannot leave a state exactly on the edge
const DURATION_MARGIN: f64 = 0.999;

/// Damping ratio and undamped angular frequency in radians per second
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(module = "fleaspring", frozen, get_all, sequence, skip_from_py_object)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringTuning {
    /// Damping ratio, with critical damping at one
    pub damping: f64,
    /// Undamped angular frequency in radians per second
    pub speed: f64,
}

impl Default for SpringTuning {
    fn default() -> Self {
        Self {
            damping: 1.0,
            speed: 1.0,
        }
    }
}

/// Position in units and velocity in units per second
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(module = "fleaspring", frozen, get_all, sequence, skip_from_py_object)
)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpringState {
    /// Position in units
    pub position: f64,
    /// Velocity in units per second
    pub velocity: f64,
}

/// Why [`Spring::evaluate`] could not produce a state. The messages match
/// the errors of the Python implementation it replaces
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvaluationError {
    /// The tuning's speed is zero
    ZeroSpeed,
    /// An exponential overflowed, as with a large negative elapsed time
    ExpOverflow,
    /// The oscillation angle is infinite, as with an infinite elapsed time
    InfiniteAngle,
}

impl fmt::Display for EvaluationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ZeroSpeed => "float division by zero",
            Self::ExpOverflow => "math range error",
            Self::InfiniteAngle => "math domain error",
        })
    }
}

impl std::error::Error for EvaluationError {}

/// A spring starting at rest at the given position
#[cfg_attr(
    feature = "python",
    pyo3::pyclass(module = "fleaspring", subclass, dict, weakref, skip_from_py_object)
)]
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    /// Where the spring is heading. Changing it keeps the last rebase
    pub target: f64,
    /// How the spring moves
    pub tuning: SpringTuning,
    /// How close to the target, in units, counts as at rest. Speed must also
    /// be below twice this, in units per second. Zero, negative, and NaN
    /// values mean the spring never comes to rest
    pub precision: f64,
    start: SpringState,
}

impl Default for Spring {
    fn default() -> Self {
        Self::new(0.0, SpringTuning::default())
    }
}

impl Spring {
    /// Start at rest with the target at the initial position, with
    /// [`DEFAULT_PRECISION`]
    pub fn new(position: f64, tuning: SpringTuning) -> Self {
        Self {
            target: position,
            tuning,
            precision: DEFAULT_PRECISION,
            start: SpringState {
                position,
                velocity: 0.0,
            },
        }
    }

    /// Like [`Spring::new`], with [`UNIT_PRECISION`] for values between 0 and 1.
    /// They may still overshoot past either end.
    pub fn unit(position: f64, tuning: SpringTuning) -> Self {
        Self::new(position, tuning).with_precision(UNIT_PRECISION)
    }

    /// Replace the precision
    #[must_use]
    pub fn with_precision(self, precision: f64) -> Self {
        Self { precision, ..self }
    }

    /// The state the spring was last rebased to
    pub fn start(&self) -> SpringState {
        self.start
    }

    /// Restart elapsed time from this position and velocity
    pub fn rebase(&mut self, state: SpringState) {
        self.start = state;
    }

    /// Sample the spring at a time in seconds since its last rebase
    pub fn evaluate(&self, elapsed: f64) -> Result<SpringState, EvaluationError> {
        let SpringTuning { damping, speed } = self.tuning;
        let time = speed * elapsed;
        let squared = damping * damping;

        // Under-dampened
        let (root, cos_part, sin_part) = if squared < 1.0 {
            let root = (1.0 - squared).sqrt();
            let decay = exp(-damping * time)? / root;
            let angle = root * time;
            if angle.is_infinite() {
                return Err(EvaluationError::InfiniteAngle);
            }
            let (sin, cos) = angle.sin_cos();
            (root, decay * cos, decay * sin)

        // Critically-dampened
        } else if squared == 1.0 {
            let decay = exp(-damping * time)?;
            (1.0, decay, decay * time)

        // Over-dampened
        } else {
            let root = (squared - 1.0).sqrt();
            let slow = exp((-damping + root) * time)? / (2.0 * root);
            let fast = exp((-damping - root) * time)? / (2.0 * root);
            (root, slow + fast, slow - fast)
        };

        if speed == 0.0 {
            return Err(EvaluationError::ZeroSpeed);
        }

        let offset = self.target - self.start.position;
        let remaining = root * cos_part + damping * sin_part;

        return Ok(SpringState {
            position: self.target - remaining * offset + sin_part / speed * self.start.velocity,
            velocity: speed * sin_part * offset
                + (root * cos_part - damping * sin_part) * self.start.velocity,
        });
    }

    /// Test both the distance to the target and the speed at the sampled state
    pub fn at_rest(&self, state: SpringState) -> bool {
        (self.target - state.position).abs() < self.precision
            && state.velocity.abs() < self.precision * REST_SPEED_RATIO
    }

    /// Seconds after the last rebase from which [`Spring::at_rest`] holds
    ///
    /// This is an upper bound from the decay envelope of the motion, so it is
    /// never early, and usually late by a small fraction of the whole motion.
    /// It is infinite when the spring never settles, such as without damping,
    /// and zero when the spring already starts at rest
    pub fn approximate_duration(&self) -> f64 {
        let SpringTuning { damping, speed } = self.tuning;
        let offset = self.start.position - self.target;
        let velocity = self.start.velocity;

        if self.precision.is_nan() || self.precision <= 0.0 {
            return f64::INFINITY;
        }
        if offset.is_nan() || velocity.is_nan() {
            return f64::NAN;
        }
        if offset.is_infinite() || velocity.is_infinite() {
            return f64::INFINITY;
        }

        // Without decay the spring only stays at rest if it never moves
        if !(damping > 0.0 && speed > 0.0) {
            if offset == 0.0 && velocity == 0.0 {
                return 0.0;
            }
            return f64::INFINITY;
        }

        let distance_tolerance = self.precision * DURATION_MARGIN;
        let speed_tolerance = distance_tolerance * REST_SPEED_RATIO;
        let squared = damping * damping;
        let distance_growth = velocity + damping * speed * offset;
        let speed_growth = speed * (speed * offset + damping * velocity);

        // Rest needs both bounds. Each side takes the tighter of two bounds with
        // min, which skips a NaN from overflow; if both sides of one are NaN,
        // there is no finite answer
        let settled = |distance_time: f64, speed_time: f64| {
            if distance_time.is_nan() || speed_time.is_nan() {
                return f64::INFINITY;
            }
            return distance_time.max(speed_time);
        };

        // Every regime stays under a line times its slowest exponential. This
        // is exact at critical damping and tight near it, where the other
        // bounds divide by a vanishing frequency
        let linear_distance = |rate: f64| {
            linear_envelope_time(
                offset.abs(),
                distance_growth.abs(),
                distance_tolerance,
                rate,
            )
        };
        let linear_speed = |rate: f64| {
            linear_envelope_time(velocity.abs(), speed_growth.abs(), speed_tolerance, rate)
        };

        if squared < 1.0 {
            // Both oscillating parts share one decaying envelope
            let damped_speed = speed * (1.0 - squared).sqrt();
            let rate = damping * speed;
            let distance = offset.hypot(distance_growth / damped_speed);
            let peak_speed = velocity.hypot(speed_growth / damped_speed);
            return settled(
                envelope_time(distance, distance_tolerance, rate).min(linear_distance(rate)),
                envelope_time(peak_speed, speed_tolerance, rate).min(linear_speed(rate)),
            );
        }

        if squared == 1.0 {
            return settled(linear_distance(speed), linear_speed(speed));
        }

        // Two decaying exponentials. The product of the rates is speed squared,
        // which keeps the slow rate accurate for heavy damping
        let fast = -speed * (damping + (squared - 1.0).sqrt());
        let slow = speed * speed / fast;
        let slow_part = (velocity - fast * offset) / (slow - fast);
        let fast_part = offset - slow_part;
        let rates = [-slow, -fast];
        return settled(
            two_exponential_time(
                [slow_part.abs(), fast_part.abs()],
                rates,
                distance_tolerance,
            )
            .min(linear_distance(-slow)),
            two_exponential_time(
                [(slow * slow_part).abs(), (fast * fast_part).abs()],
                rates,
                speed_tolerance,
            )
            .min(linear_speed(-slow)),
        );
    }
}
