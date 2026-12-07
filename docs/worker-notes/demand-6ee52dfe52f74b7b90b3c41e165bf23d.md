# demand-6ee52dfe notes
Post-check flagged SLF001 at python/pyo3/tests/test_pyo3_parity.py:190 although the gate ruff passes.
Cause: per-file-ignores in python/ruff.toml use 'python/...' paths, which match only when ruff runs from the repo root with --config.
Fix: prefix the patterns with '**/' and drop 'python/' so they match from either root; then run ruff both ways and the gate.
Ignore patterns fixed (snapshot committed them); ruff passes from repo root and from python/. Running gate.
- 2026-12-07T22:57:31Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-6ee52dfe52f74b7b90b3c41e165bf23d.md, python/pyo3/tests/test_pyo3_parity.py, python/ruff.toml.
- 2026-12-07T22:58:32Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/worker-notes/demand-6ee52dfe52f74b7b90b3c41e165bf23d.md, python/pyo3/tests/test_pyo3_parity.py, python/ruff.toml.
- 2026-12-07T22:59:32Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-6ee52dfe52f74b7b90b3c41e165bf23d.md, python/pyo3/tests/test_pyo3_parity.py, python/ruff.toml.
Gate exit 0, GATE GREEN; wheel step ran; parity tests pass. Done.
