Fix the reported Python number-form typing findings without changing dispatch behavior.
Read repository rules and inspect the existing wrapper, generator, and tests.
Run focused Python tests and configured lint checks; the factory runs the full gate.
Narrowed callable exports and optional module paths, and corrected dynamic ctypes value/field typing; running focused lint and regression tests next.
Added a typed ctypes ratio record and casts at ABI boundaries; focused number-form, fixture replay, and time-frame tests are running.
192 focused tests passed (2 wheel-only skips); Pyright, Refurb, Python Ruff/format, Rust fmt/clippy, lint checker and generator check passed. mw-test chose Cargo for Python files, so used the gate pytest command directly.
Assistant examples/self-test and language coverage checks passed; rebuilding the installed wheel and checking additional package consumers.
Additional package consumer tests passed: 6061 passed, 1 skipped in 13.78 s. All Rust/C/Python number-form generator checks passed; installed-wheel verification is the final check.
Finished: installed wheel number forms/replay/backend checks passed (170 tests, 8.13 s), and wheel licence check passed. All reported Pyright findings and focused lint checks are clean; full gate intentionally left to factory.
