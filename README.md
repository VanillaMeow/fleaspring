# fleaspring

A damped spring solved in closed form, written in Rust, with Python 3.15 bindings built by maturin. It started as a port of Fleasion's spring.

Each sample takes the time in seconds since the last rebase, so the result doesn't depend on frame rate, and reading a sample doesn't change the spring.

```python
from fleaspring import Spring, SpringTuning

spring = Spring(position=0.0, tuning=SpringTuning(damping=1.1, speed=18.0))
spring.target = 100.0
state = spring.evaluate(elapsed=0.15)

# Reverse direction while preserving the current position and velocity
spring.rebase(state)
spring.target = 0.0
next_frame = spring.evaluate(elapsed=1 / 60)

# Opacity, progress, and other values between 0 and 1
fade = Spring.unit(tuning=SpringTuning(damping=1.1, speed=18.0))
fade.target = 1.0
seconds = fade.approximate_duration()
```

## Coming to rest

A spring is at rest when it is closer to the target than its `precision` and slower than twice its `precision` per second. `Spring()` defaults to a precision of 0.5, which suits pixels. `Spring.unit()` makes the same spring with a default of 0.001, for values between 0 and 1 that may overshoot past either end. Both take `precision=`, and the attribute can be changed later. It must be positive.

`approximate_duration()` returns the seconds after the last rebase from which `at_rest()` holds. It is an upper bound from the decay envelope of the motion, so it is never early. On typical interface springs it is usually within a few milliseconds of the real settle time, and at most about 0.2 seconds late. It is infinite for a spring that never settles, such as one with no damping.

## Animating a value

Each call into the native module costs more than the spring math itself, so a frame is fastest with one call. `position_at(elapsed)` returns the position alone, without building a `SpringState`, and `approximate_duration()` once per retarget says when to stop:

```python
duration = spring.approximate_duration()

# Each frame
position = spring.position_at(elapsed)
finished = elapsed >= duration
```

This takes about 100 ns a frame, against about 170 ns for `spring.at_rest(spring.evaluate(elapsed))`. Use `evaluate()` when retargeting, since `rebase()` needs the velocity too.

## Value types

`SpringTuning` holds the damping ratio and the undamped angular frequency in radians per second. `SpringState` holds a position and a velocity. Both are frozen native classes that unpack, index, hash, and compare like named tuples, so `state == (1.0, 0.0)` holds, but neither is a `tuple` subclass. Anywhere a spring takes a tuning or a state, a plain pair of floats works too.

## Install

```sh
uv add fleaspring
```

PyPI has wheels for Linux x86_64 and aarch64 (manylinux 2.28), Windows x64, and macOS universal2. Each wheel works on Python 3.15 and later. Other platforms build from the sdist, which needs a Rust toolchain.

## Rust

The same code is a plain Rust crate. Without the `python` feature it has no dependencies.

```toml
[dependencies]
fleaspring = { git = "https://github.com/VanillaMeow/fleaspring" }
```

```rust
use fleaspring::{Spring, SpringTuning};

let mut opacity = Spring::unit(0.0, SpringTuning { damping: 1.1, speed: 18.0 });
opacity.target = 1.0;
let settled = opacity.approximate_duration();
```

`Spring::new` uses `DEFAULT_PRECISION` and `Spring::unit` uses `UNIT_PRECISION`. `with_precision` sets any other value.

## Releases

Pushing a `vX.Y.Z` tag that matches the version in `Cargo.toml` builds and tests the wheels and sdist, uploads them to PyPI, and attaches them to a GitHub release. The upload uses PyPI trusted publishing, so the repository stores no PyPI token.

## Build

Run `uv sync` to install the release extension in the project environment. Run `uv build --wheel` to build an installable wheel in `dist/`. Both commands require Cargo and a Rust compiler with edition 2024 support.

Run `just check` for formatting, Clippy, Ruff, and Pyright. Run `just test` for the Rust tests and the Python tests.

## Time a frame

Fleasion's collapsible section uses a damping ratio of 1.1 and an opening speed of 18. To time the two spring calls on that frame, run this from the project.

```sh
uv run python -m timeit \
  -s 'from fleaspring import Spring, SpringTuning' \
  -s 's = Spring(tuning=SpringTuning(1.1, 18.0)); s.target = 100.0' \
  's.at_rest(s.evaluate(0.016))'
```
