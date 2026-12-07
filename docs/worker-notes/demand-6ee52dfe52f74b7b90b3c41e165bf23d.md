# demand-6ee52dfe notes
Post-check flagged SLF001 at python/pyo3/tests/test_pyo3_parity.py:190 although the gate ruff passes.
Cause: per-file-ignores in python/ruff.toml use 'python/...' paths, which match only when ruff runs from the repo root with --config.
Fix: prefix the patterns with '**/' and drop 'python/' so they match from either root; then run ruff both ways and the gate.
Ignore patterns fixed (snapshot committed them); ruff passes from repo root and from python/. Running gate.
