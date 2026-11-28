"""A damped spring solved in closed form, so it can be read or retargeted at any time."""

from collections.abc import Iterator
from typing import ClassVar, Final, Literal, Self, SupportsIndex, final, overload

DEFAULT_PRECISION: Final[float]
"""Default precision of `Spring`, suited to values in pixels."""

UNIT_PRECISION: Final[float]
"""Default precision of `Spring.unit`, finer than one step of 8-bit alpha."""

type _StateLike = SpringState | tuple[float, float]
type _TuningLike = SpringTuning | tuple[float, float]

@final
class SpringState:
    """Where a spring is and how fast it is moving, in units and units a second.

    Unpacks, indexes, hashes, and compares like a named tuple, so
    ``state == (position, velocity)`` holds, but it is not a `tuple`.
    """

    __match_args__ = ('position', 'velocity')
    _fields: ClassVar[tuple[Literal['position'], Literal['velocity']]]
    @property
    def position(self) -> float:
        """Position in units."""
    @property
    def velocity(self) -> float:
        """Velocity in units a second."""
    def __new__(cls, position: float, velocity: float) -> Self: ...
    def __len__(self) -> Literal[2]: ...
    @overload
    def __getitem__(self, index: SupportsIndex, /) -> float: ...
    @overload
    def __getitem__(self, index: slice, /) -> tuple[float, ...]: ...
    def __iter__(self) -> Iterator[float]: ...
    def __hash__(self) -> int: ...
    def __eq__(self, other: object, /) -> bool: ...
    def __ne__(self, other: object, /) -> bool: ...
    def __lt__(self, other: _StateLike, /) -> bool: ...
    def __le__(self, other: _StateLike, /) -> bool: ...
    def __gt__(self, other: _StateLike, /) -> bool: ...
    def __ge__(self, other: _StateLike, /) -> bool: ...
    def __getnewargs__(self) -> tuple[float, float]: ...

@final
class SpringTuning:
    """How a spring moves.

    Unpacks, indexes, hashes, and compares like a named tuple, so
    ``tuning == (damping, speed)`` holds, but it is not a `tuple`.
    """

    __match_args__ = ('damping', 'speed')
    _fields: ClassVar[tuple[Literal['damping'], Literal['speed']]]
    @property
    def damping(self) -> float:
        """The damping ratio.

        Below 1 the spring overshoots and oscillates, 1 is critically damped,
        and above 1 it creeps into place without overshooting.
        """
    @property
    def speed(self) -> float:
        """The undamped angular frequency in radians per second; higher is snappier."""
    def __new__(cls, damping: float, speed: float) -> Self: ...
    def __len__(self) -> Literal[2]: ...
    @overload
    def __getitem__(self, index: SupportsIndex, /) -> float: ...
    @overload
    def __getitem__(self, index: slice, /) -> tuple[float, ...]: ...
    def __iter__(self) -> Iterator[float]: ...
    def __hash__(self) -> int: ...
    def __eq__(self, other: object, /) -> bool: ...
    def __ne__(self, other: object, /) -> bool: ...
    def __lt__(self, other: _TuningLike, /) -> bool: ...
    def __le__(self, other: _TuningLike, /) -> bool: ...
    def __gt__(self, other: _TuningLike, /) -> bool: ...
    def __ge__(self, other: _TuningLike, /) -> bool: ...
    def __getnewargs__(self) -> tuple[float, float]: ...

class Spring:
    """A damped spring heading for a target.

    The motion is solved exactly rather than stepped, so the state at any time
    since the last rebase is a single evaluation, whatever the frame rate.

    Parameters
    ----------
    position
        Where the spring starts, at rest. The target starts here too.
    tuning
        How it moves; see `SpringTuning`. Defaults to a damping ratio and
        speed of 1.
    precision
        How close to the target, in units, counts as at rest; see `at_rest`.

    Raises
    ------
    ValueError
        If `precision` is not positive.
    """

    target: float
    """Where the spring is heading. Changing it keeps the last rebase."""

    @property
    def tuning(self) -> SpringTuning:
        """How the spring moves. Also accepts a ``(damping, speed)`` tuple."""
    @tuning.setter
    def tuning(self, value: _TuningLike, /) -> None: ...

    precision: float
    """How close to the target, in units, counts as at rest.

    Speed must also be below twice this, in units a second. Setting a value
    that is not positive raises `ValueError`.
    """

    def __new__(
        cls, position: float = 0.0, tuning: _TuningLike | None = None, precision: float = 0.5
    ) -> Self: ...
    @classmethod
    def unit(
        cls, position: float = 0.0, tuning: _TuningLike | None = None, precision: float = 0.001
    ) -> Self:
        """A spring for values between 0 and 1, such as opacity or progress.

        The same as calling the class, with a finer default precision. The
        value may still overshoot past either end.

        Parameters
        ----------
        position
            Where the spring starts, at rest. The target starts here too.
        tuning
            How it moves; see `SpringTuning`.
        precision
            How close to the target counts as at rest; see `at_rest`.

        Raises
        ------
        ValueError
            If `precision` is not positive.
        """
    def evaluate(self, elapsed: float) -> SpringState:
        """The state `elapsed` seconds after the last rebase.

        Reading a state leaves the spring unchanged.

        Parameters
        ----------
        elapsed
            Seconds since the spring was last rebased.

        Returns
        -------
        SpringState
            The position and velocity at that time.

        Raises
        ------
        ZeroDivisionError
            If the tuning's speed is zero.
        OverflowError
            If an exponential overflows, as with a large negative `elapsed`.
        ValueError
            If the oscillation angle is infinite, as with an infinite `elapsed`.
        """
    def position_at(self, elapsed: float) -> float:
        """The position alone, `elapsed` seconds after the last rebase.

        Faster than `evaluate` when the velocity is not needed, as on most
        frames of an animation. Pair it with `approximate_duration` to know
        when to stop without calling `at_rest`.

        Parameters
        ----------
        elapsed
            Seconds since the spring was last rebased.

        Returns
        -------
        float
            The position at that time.

        Raises
        ------
        ZeroDivisionError, OverflowError, ValueError
            As for `evaluate`.
        """
    def rebase(self, state: _StateLike) -> None:
        """Restart the clock from this state, keeping the target and tuning.

        Parameters
        ----------
        state
            The new starting position and velocity, usually the latest state
            from `evaluate`, so a retargeted spring keeps its momentum.
        """
    def at_rest(self, state: _StateLike) -> bool:
        """Whether a state is close enough to the target and slow enough to stop.

        Parameters
        ----------
        state
            A position and velocity, usually from `evaluate`.

        Returns
        -------
        bool
            True when the distance to the target is below `precision` and the
            speed is below twice `precision` a second.
        """
    def approximate_duration(self) -> float:
        """Seconds after the last rebase from which the spring stays at rest.

        This is an upper bound, so it is never early. On typical interface
        springs it is a few milliseconds late, and at most about 0.2 seconds.

        Returns
        -------
        float
            Zero if the spring starts at rest, infinity if it never settles,
            as with no damping, and NaN if the target or state is NaN.
        """
