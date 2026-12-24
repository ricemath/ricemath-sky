# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of tests/features/r_uncertain_scalars.feature.

Each scenario is a test_that block of r/tests/testthat/test-uncertain.R (marked by a comment
`# Scenario: <name>`). Needs R and target/release/libricemath_sky_capi.so.
"""

import os
import re
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
R_TEST = ROOT / "r/tests/testthat/test-uncertain.R"
SCENARIOS = re.findall(r"^# Scenario: (.+)$", R_TEST.read_text(), flags=re.MULTILINE)


def test_every_scenario_is_in_the_feature_file() -> None:
    """Each R test block names a scenario of the feature file."""
    feature = (ROOT / "tests/features/r_uncertain_scalars.feature").read_text()
    assert len(set(SCENARIOS)) == 5
    for name in SCENARIOS:
        assert f"Scenario: {name}" in feature


@pytest.mark.skipif(shutil.which("Rscript") is None, reason="R is not installed")
def test_r_scenarios_pass() -> None:
    """Run the R tests: all scenarios pass."""
    env = os.environ | {"PATH": f"{Path.home()}/.local/rlang/bin:{os.environ['PATH']}"}
    done = subprocess.run(
        ["bash", str(ROOT / "r/tests/run.sh")],
        capture_output=True,
        text=True,
        check=False,
        env=env,
        timeout=50,
    )
    assert done.returncode == 0, done.stdout[-2000:] + done.stderr[-2000:]
