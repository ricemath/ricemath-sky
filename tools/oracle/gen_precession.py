"""Fixture generator of the precession and galactic rows: tests/data/precession.tsv.

Run from the repository root:
nice -n 10 python3 -I tools/oracle/gen_precession.py --date YYYY-MM-DD
Imports formulas.py read-only. Route O: mpmath at 40 digits; route S: the inverse rotation
(precession back, galactic back); route X: numpy float64 rotation matrices.
"""

from __future__ import annotations

import argparse
import importlib.util
import math
import pathlib
import sys

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
VERSION = "1.0"
EPS = 2.0**-52
ARCSEC = mp.pi / 648000
EPOCHS = [2231_?0 if False else 0.0][:0]
