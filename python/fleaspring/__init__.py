"""A damped spring that can be sampled or retargeted at any time."""

from __future__ import annotations

from ._native import (
    DEFAULT_PRECISION,
    UNIT_PRECISION,
    Spring,
    SpringState,
    SpringTuning,
)

__all__ = [
    'DEFAULT_PRECISION',
    'UNIT_PRECISION',
    'Spring',
    'SpringState',
    'SpringTuning',
]
