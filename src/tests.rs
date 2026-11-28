use crate::{Spring, SpringState, SpringTuning, UNIT_PRECISION};

const DAMPINGS: [f64; 10] = [
    0.05, 0.3, 0.65, 0.99, 0.999_999, 1.0, 1.000_001, 1.1, 2.0, 8.0,
];
const SPEEDS: [f64; 4] = [1.0, 13.0, 18.0, 60.0];
const OFFSETS: [f64; 6] = [-100.0, -1.0, -0.001, 0.0, 1.0, 37.0];
const VELOCITIES: [f64; 5] = [-50.0, -5.0, 0.0, 2.0, 400.0];
const PRECISIONS: [f64; 2] = [0.5, UNIT_PRECISION];

fn springs() -> impl Iterator<Item = Spring> {
    DAMPINGS.into_iter().flat_map(|damping| {
        SPEEDS.into_iter().flat_map(move |speed| {
            OFFSETS.into_iter().flat_map(move |offset| {
                VELOCITIES.into_iter().flat_map(move |velocity| {
                    PRECISIONS.into_iter().map(move |precision| {
                        let mut spring = Spring::new(10.0, SpringTuning { damping, speed })
                            .with_precision(precision);
                        spring.target = 10.0 - offset;
                        spring.rebase(SpringState {
                            position: 10.0,
                            velocity,
                        });
                        spring
                    })
                })
            })
        })
    })
}

/// Last sampled time before `horizon` at which the spring was not at rest
fn last_moving(spring: &Spring, horizon: f64) -> Option<f64> {
    let steps = 20_000;
    return (0..=steps)
        .rev()
        .map(|step| horizon * f64::from(step) / f64::from(steps))
        .find(|&time| !spring.at_rest(spring.evaluate(time).expect("finite time")));
}

#[test]
fn duration_is_never_early() {
    for spring in springs() {
        let duration = spring.approximate_duration();
        assert!(
            duration.is_finite() && duration >= 0.0,
            "{spring:?}: {duration}"
        );
        assert!(spring.at_rest(spring.evaluate(duration).expect("finite time")));

        // Rest holds from the duration until well past it
        let Some(moving) = last_moving(&spring, duration * 3.0 + 1.0) else {
            continue;
        };
        assert!(
            moving < duration,
            "{spring:?} moves at {moving} after {duration}"
        );

        // Typical interface springs settle within a few frames of the estimate
        let SpringTuning { damping, speed } = spring.tuning;
        let typical = (0.3..=2.0).contains(&damping)
            && speed >= 13.0
            && spring.start().velocity.abs() <= 50.0;
        if typical {
            assert!(
                duration - moving < 0.2,
                "{spring:?}: {moving} vs {duration}"
            );
        }
    }
}

#[test]
fn duration_edge_cases() {
    let tuning = SpringTuning {
        damping: 1.1,
        speed: 18.0,
    };
    let mut spring = Spring::new(5.0, tuning);
    assert_eq!(spring.approximate_duration(), 0.0);

    spring.target = 6.0;
    assert!(spring.approximate_duration() > 0.0);
    assert_eq!(
        spring.with_precision(0.0).approximate_duration(),
        f64::INFINITY
    );
    assert_eq!(
        spring.with_precision(-1.0).approximate_duration(),
        f64::INFINITY
    );
    assert_eq!(
        spring.with_precision(f64::NAN).approximate_duration(),
        f64::INFINITY
    );
    assert_eq!(
        spring.with_precision(f64::INFINITY).approximate_duration(),
        0.0
    );

    spring.tuning.damping = 0.0;
    assert_eq!(spring.approximate_duration(), f64::INFINITY);
    spring.tuning = SpringTuning {
        damping: 1.0,
        speed: 0.0,
    };
    assert_eq!(spring.approximate_duration(), f64::INFINITY);
    spring.target = 5.0;
    assert_eq!(spring.approximate_duration(), 0.0);

    spring.target = f64::NAN;
    spring.tuning = tuning;
    assert!(spring.approximate_duration().is_nan());

    // Overflowing intermediate values give no finite bound, never an early one
    for damping in [0.5, 1.0, 1.5] {
        spring.tuning = SpringTuning {
            damping,
            speed: 18.0,
        };
        for target in [f64::INFINITY, -f64::INFINITY, 1e308, -1e308] {
            spring.target = target;
            assert_eq!(spring.approximate_duration(), f64::INFINITY, "{spring:?}");
        }
    }

    // A nudge too small to ever leave the precision is at rest from the start
    let mut nudged = Spring::new(
        0.0,
        SpringTuning {
            damping: 1.0,
            speed: 18.0,
        },
    );
    nudged.rebase(SpringState {
        position: 0.0,
        velocity: 1e-4,
    });
    assert_eq!(nudged.approximate_duration(), 0.0);
}

#[test]
fn precision_sets_rest_thresholds() {
    let mut spring = Spring::unit(0.0, SpringTuning::default());
    spring.target = 1.0;
    assert!(spring.at_rest(SpringState {
        position: 0.9995,
        velocity: 0.0019
    }));
    assert!(!spring.at_rest(SpringState {
        position: 0.999,
        velocity: 0.0
    }));
    assert!(!spring.at_rest(SpringState {
        position: 1.0,
        velocity: 0.002
    }));
    assert_eq!(Spring::default().precision, crate::DEFAULT_PRECISION);
}
