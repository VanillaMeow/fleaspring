"""Check the Python API against values from Fleasion's spring solver."""

from __future__ import annotations

from copy import copy, deepcopy
from inspect import ismethoddescriptor
from math import inf, nan
from unittest import TestCase

from fleaspring import (
    DEFAULT_PRECISION,
    UNIT_PRECISION,
    Spring,
    SpringState,
    SpringTuning,
)


class TestSpring(TestCase):
    def test_extension_type(self) -> None:
        self.assertTrue(ismethoddescriptor(Spring.evaluate))
        self.assertTrue(ismethoddescriptor(Spring.rebase))
        self.assertTrue(ismethoddescriptor(Spring.at_rest))

    def test_copy_preserves_motion(self) -> None:
        spring = Spring(3.0, SpringTuning(0.6, 20.0))
        spring.rebase(SpringState(2.0, -5.0))
        spring.target = 10.0
        duplicate = copy(spring)
        self.assertIsInstance(duplicate.tuning, SpringTuning)
        self.assertEqual(duplicate.tuning, spring.tuning)
        self.assertEqual(duplicate.evaluate(0.1), spring.evaluate(0.1))
        duplicate.target = 20.0
        self.assertEqual(spring.target, 10.0)

    def test_motion(self) -> None:
        cases = (
            (0.4, -3.3006983375434986, -74.29227901913615),
            (1.0, -1.0800779385619712, -42.42262169822022),
            (1.6, 0.09621268427176966, -29.241733855040323),
        )
        for damping, position, velocity in cases:
            with self.subTest(damping=damping):
                spring = Spring(position=3.5, tuning=SpringTuning(damping, 12.0))
                spring.target = -7.0
                spring.rebase(state=SpringState(position=3.5, velocity=2.25))
                state = spring.evaluate(elapsed=0.125)
                self.assertIsInstance(state, SpringState)
                self.assertAlmostEqual(state.position, position)
                self.assertAlmostEqual(state.velocity, velocity)
                self.assertEqual(spring.evaluate(0.125), state)

                spring.rebase(state)
                spring.target = 100.0
                spring.tuning = SpringTuning(damping=1.0, speed=18.0)
                current_position, current_velocity = spring.evaluate(0.0)
                self.assertAlmostEqual(current_position, state.position)
                self.assertEqual(current_velocity, state.velocity)

    def test_rest_boundaries(self) -> None:
        spring = Spring()
        self.assertEqual(spring.tuning, (1.0, 1.0))
        self.assertEqual(spring.evaluate(0.5), (0.0, 0.0))
        spring.target = 8.0
        self.assertTrue(spring.at_rest(state=SpringState(7.51, -0.99)))
        self.assertFalse(spring.at_rest(SpringState(7.5, 0.0)))
        self.assertFalse(spring.at_rest(SpringState(8.0, -1.0)))

    def test_numerical_errors(self) -> None:
        spring = Spring(tuning=SpringTuning(1.0, 0.0))
        with self.assertRaises(ZeroDivisionError):
            spring.evaluate(1.0)
        spring.tuning = SpringTuning(1.0, 1.0)
        with self.assertRaises(OverflowError):
            spring.evaluate(-1000.0)
        spring.tuning = SpringTuning(0.5, 1.0)
        with self.assertRaises(ValueError):
            spring.evaluate(inf)


class TestSpringState(TestCase):
    def test_fields(self) -> None:
        state = SpringState(velocity=-2.0, position=1.5)
        self.assertEqual(state.position, 1.5)
        self.assertEqual(state.velocity, -2.0)
        self.assertEqual(SpringState._fields, ('position', 'velocity'))
        self.assertEqual(repr(state), 'SpringState(position=1.5, velocity=-2.0)')
        with self.assertRaises(AttributeError):
            state.position = 0.0  # pyright: ignore[reportAttributeAccessIssue]

    def test_sequence(self) -> None:
        state = SpringState(1.5, -2.0)
        position, velocity = state
        self.assertEqual((position, velocity), (1.5, -2.0))
        self.assertEqual(len(state), 2)
        self.assertEqual(state[0], 1.5)
        self.assertEqual(state[-1], -2.0)
        self.assertEqual(state[:], (1.5, -2.0))
        with self.assertRaises(IndexError):
            state[2]
        match state:
            case SpringState(matched, _):
                self.assertEqual(matched, 1.5)

    def test_tuple_equality(self) -> None:
        state = SpringState(1.5, -2.0)
        self.assertEqual(state, (1.5, -2.0))
        self.assertEqual((1.5, -2.0), state)
        self.assertEqual(state, SpringState(1.5, -2.0))
        self.assertNotEqual(state, (1.5, 2.0))
        self.assertNotEqual(state, 'state')
        self.assertLess(state, SpringState(2.0, 0.0))
        self.assertEqual(hash(state), hash((1.5, -2.0)))
        self.assertIn((1.5, -2.0), {state})

    def test_copy(self) -> None:
        state = SpringState(1.5, -2.0)
        for duplicate in (copy(state), deepcopy(state)):
            self.assertIsInstance(duplicate, SpringState)
            self.assertEqual(duplicate, state)

        spring = Spring(3.0, SpringTuning(0.6, 20.0))
        spring.rebase(state)
        restored = deepcopy(spring)
        self.assertEqual(restored.evaluate(0.1), spring.evaluate(0.1))

    def test_plain_tuples(self) -> None:
        spring = Spring(tuning=SpringTuning(0.6, 20.0))
        spring.target = 8.0
        spring.rebase((2.0, -5.0))
        self.assertEqual(spring.evaluate(0.0), (2.0, -5.0))
        self.assertTrue(spring.at_rest((7.9, 0.5)))
        with self.assertRaises(ValueError):
            spring.at_rest((1.0, 2.0, 3.0))  # pyright: ignore[reportArgumentType]


class TestSpringTuning(TestCase):
    def test_fields(self) -> None:
        tuning = SpringTuning(speed=18.0, damping=1.1)
        self.assertEqual(tuning.damping, 1.1)
        self.assertEqual(tuning.speed, 18.0)
        self.assertEqual(SpringTuning._fields, ('damping', 'speed'))
        self.assertEqual(repr(tuning), 'SpringTuning(damping=1.1, speed=18.0)')
        with self.assertRaises(AttributeError):
            tuning.speed = 0.0  # pyright: ignore[reportAttributeAccessIssue]

    def test_sequence(self) -> None:
        tuning = SpringTuning(1.1, 18.0)
        damping, speed = tuning
        self.assertEqual((damping, speed), (1.1, 18.0))
        self.assertEqual(tuning[-1], 18.0)
        self.assertEqual(tuning, (1.1, 18.0))
        self.assertEqual(hash(tuning), hash((1.1, 18.0)))
        match tuning:
            case SpringTuning(matched, _):
                self.assertEqual(matched, 1.1)

    def test_copy(self) -> None:
        tuning = SpringTuning(1.1, 18.0)
        for duplicate in (copy(tuning), deepcopy(tuning)):
            self.assertIsInstance(duplicate, SpringTuning)
            self.assertEqual(duplicate, tuning)

    def test_spring_attribute(self) -> None:
        spring = Spring(tuning=(0.6, 20.0))
        self.assertIsInstance(spring.tuning, SpringTuning)
        self.assertEqual(spring.tuning, SpringTuning(0.6, 20.0))
        spring.tuning = SpringTuning(1.1, 18.0)
        self.assertEqual(spring.tuning, (1.1, 18.0))
        spring.tuning = (1.0, 5.0)
        self.assertEqual(spring.tuning, SpringTuning(1.0, 5.0))
        with self.assertRaises(TypeError):
            spring.tuning = 'tuning'  # pyright: ignore[reportAttributeAccessIssue]


class TestPrecision(TestCase):
    def test_defaults(self) -> None:
        self.assertEqual(Spring().precision, DEFAULT_PRECISION)
        self.assertEqual(Spring.unit().precision, UNIT_PRECISION)
        self.assertEqual(Spring(precision=0.01).precision, 0.01)
        self.assertEqual(Spring.unit(precision=0.01).precision, 0.01)

    def test_validation(self) -> None:
        spring = Spring()
        for invalid in (0.0, -1.0, nan):
            with self.subTest(precision=invalid):
                with self.assertRaises(ValueError):
                    Spring(precision=invalid)
                with self.assertRaises(ValueError):
                    Spring.unit(precision=invalid)
                with self.assertRaises(ValueError):
                    spring.precision = invalid
        self.assertEqual(spring.precision, DEFAULT_PRECISION)

    def test_rest_thresholds(self) -> None:
        spring = Spring.unit(tuning=SpringTuning(1.1, 18.0))
        spring.target = 1.0
        self.assertTrue(spring.at_rest((0.9995, 0.0019)))
        self.assertFalse(spring.at_rest((0.999, 0.0)))
        self.assertFalse(spring.at_rest((1.0, 0.002)))
        spring.precision = 0.5
        self.assertTrue(spring.at_rest((0.6, 0.9)))

    def test_unit(self) -> None:
        spring = Spring.unit(0.0, (1.1, 18.0))
        self.assertIs(type(spring), Spring)
        self.assertEqual(spring.tuning, SpringTuning(1.1, 18.0))
        spring.target = 1.0
        # The default precision stops the same move 9% short
        state = spring.evaluate(0.26)
        self.assertLess(state.position, 0.92)
        self.assertFalse(spring.at_rest(state))
        coarse = Spring(0.0, SpringTuning(1.1, 18.0))
        coarse.target = 1.0
        self.assertTrue(coarse.at_rest(state))

    def test_unit_subclass(self) -> None:
        class Opacity(Spring):
            pass

        spring = Opacity.unit(0.5)
        self.assertIs(type(spring), Opacity)
        self.assertEqual(spring.precision, UNIT_PRECISION)
        self.assertEqual(spring.target, 0.5)

    def test_pickle(self) -> None:
        spring = Spring.unit(0.25, SpringTuning(0.6, 20.0), precision=0.002)
        spring.target = 1.0
        for duplicate in (copy(spring), deepcopy(spring)):
            self.assertEqual(duplicate.precision, 0.002)
            self.assertEqual(duplicate.evaluate(0.1), spring.evaluate(0.1))


class TestPositionAt(TestCase):
    def test_matches_evaluate(self) -> None:
        for damping in (0.4, 1.0, 1.6):
            spring = Spring.unit(0.0, SpringTuning(damping, 12.0))
            spring.target = 1.0
            spring.rebase((0.2, 3.0))
            for elapsed in (0.0, 0.05, 0.3, 2.0):
                with self.subTest(damping=damping, elapsed=elapsed):
                    self.assertEqual(spring.position_at(elapsed), spring.evaluate(elapsed).position)

    def test_errors(self) -> None:
        spring = Spring(tuning=SpringTuning(1.0, 0.0))
        with self.assertRaises(ZeroDivisionError):
            spring.position_at(1.0)


class TestApproximateDuration(TestCase):
    def test_never_early(self) -> None:
        for spring in (
            Spring(0.0, SpringTuning(1.1, 18.0)),
            Spring.unit(0.0, SpringTuning(0.65, 13.0)),
            Spring.unit(0.0, SpringTuning(1.0, 18.0)),
        ):
            spring.target = 1.0 if spring.precision == UNIT_PRECISION else 100.0
            spring.rebase((0.0, -3.0))
            duration = spring.approximate_duration()
            with self.subTest(spring=spring, duration=duration):
                self.assertGreater(duration, 0.0)
                for step in range(200):
                    self.assertTrue(spring.at_rest(spring.evaluate(duration + step / 100)))
                self.assertFalse(spring.at_rest(spring.evaluate(duration - 0.2)))

    def test_edges(self) -> None:
        spring = Spring(5.0, SpringTuning(1.1, 18.0))
        self.assertEqual(spring.approximate_duration(), 0.0)
        spring.target = 6.0
        spring.tuning = SpringTuning(0.0, 18.0)
        self.assertEqual(spring.approximate_duration(), inf)
