# Worker notes: SKY-PYPI-WHEELS-FIXTURE-RESULTS-BEFORE-THE-CONTAINER
- Plan: move the rustup and fixture_results cargo lines from the replay step into a new step `Rust fixture results` placed before PyO3/maturin-action.
- Add a check in tools/gate.sh's existing wheels.yml step: no cargo in a step after the maturin step, self-tested on a mutated text.
- docs/python-wheels.md describes no build step order, so no docs change expected.
- Linux jobs are not proven on a runner for this change (no runner here).
- 2026-12-10T06:48:09Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-3bdd962cb1b84ac19f9c5ceb5675f637.md, tools/gate.sh.
- 2026-12-10T06:49:09Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-3bdd962cb1b84ac19f9c5ceb5675f637.md, tools/gate.sh.
- 2026-12-10T06:50:10Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-3bdd962cb1b84ac19f9c5ceb5675f637.md, tools/gate.sh.
- 2026-12-10T06:51:11Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-3bdd962cb1b84ac19f9c5ceb5675f637.md, tools/gate.sh.
- 2026-12-10T06:52:12Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-3bdd962cb1b84ac19f9c5ceb5675f637.md, tools/gate.sh.
