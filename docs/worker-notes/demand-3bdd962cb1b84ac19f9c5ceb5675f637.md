# Worker notes: SKY-PYPI-WHEELS-FIXTURE-RESULTS-BEFORE-THE-CONTAINER
- Plan: move the rustup and fixture_results cargo lines from the replay step into a new step `Rust fixture results` placed before PyO3/maturin-action.
- Add a check in tools/gate.sh's existing wheels.yml step: no cargo in a step after the maturin step, self-tested on a mutated text.
- docs/python-wheels.md describes no build step order, so no docs change expected.
- Linux jobs are not proven on a runner for this change (no runner here).
