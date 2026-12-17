Plan: fix listed lint sites (python I001 import sorting, go findings), lower baseline. Start by inspecting tools/lint.
Fixed 3 remaining ruff I001 in python tests; go clean; baseline has 1 exception with a reason. Committing, running gate.
- 2026-12-17T17:23:56Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-0f6c36ea46904dbead54aa61a919c72f.md, python/tests/test_example.py, python/tests/test_package.py, python/tests/test_positions_and_events.py.
- 2026-12-17T17:24:57Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-0f6c36ea46904dbead54aa61a919c72f.md, python/tests/test_example.py, python/tests/test_package.py, python/tests/test_positions_and_events.py.
- 2026-12-17T17:25:59Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: docs/worker-notes/demand-0f6c36ea46904dbead54aa61a919c72f.md, python/tests/test_example.py, python/tests/test_package.py, python/tests/test_positions_and_events.py.
Lint-standard ruff.toml lacked known-first-party=pyrmathsky which python/ruff.toml (gate) has; added it so both agree.
Used isort: split so both ruff configs pass; ruff.toml unchanged (pinned by check_lints). Running gate.
- 2026-12-17T17:28:01Z launcher: no commit for 60 s; 335 s elapsed. Files changed so far: docs/worker-notes/demand-0f6c36ea46904dbead54aa61a919c72f.md, python/tests/test_example.py, python/tests/test_package.py, python/tests/test_positions_and_events.py.
- 2026-12-17T17:29:01Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: docs/worker-notes/demand-0f6c36ea46904dbead54aa61a919c72f.md, python/tests/test_example.py, python/tests/test_package.py, python/tests/test_positions_and_events.py.
- 2026-12-17T17:30:02Z launcher: no commit for 60 s; 456 s elapsed. Files changed so far: docs/worker-notes/demand-0f6c36ea46904dbead54aa61a919c72f.md, python/tests/test_example.py, python/tests/test_package.py, python/tests/test_positions_and_events.py.
