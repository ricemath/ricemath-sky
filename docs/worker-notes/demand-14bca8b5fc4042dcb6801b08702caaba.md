# demand-14bca8b5 worker notes
- Goal: make tools/gate.sh green for the pyo3 row.
- Review findings: check_lints rejects python/pyo3/Cargo.toml own [lints.*] tables and a noqa in the pyo3 test.
- Plan: read tools/lint check_lints, adapt the manifest/test, rerun gate.
- Moved pyo3 lint tables to [workspace.lints.*] + [lints] workspace=true; noqa -> python/ruff.toml per-file ignores; check_lints ok. Next: full gate.
- 2026-12-07T20:35:26Z launcher: no commit for 60 s; 123 s elapsed. Files changed so far: docs/worker-notes/demand-14bca8b5fc4042dcb6801b08702caaba.md, python/pyo3/Cargo.toml, python/pyo3/tests/test_pyo3_package.py, python/ruff.toml.
- 2026-12-07T20:36:27Z launcher: no commit for 60 s; 183 s elapsed. Files changed so far: docs/worker-notes/demand-14bca8b5fc4042dcb6801b08702caaba.md, python/pyo3/Cargo.toml, python/pyo3/tests/test_pyo3_package.py, python/ruff.toml.
- 2026-12-07T20:37:27Z launcher: no commit for 60 s; 244 s elapsed. Files changed so far: docs/worker-notes/demand-14bca8b5fc4042dcb6801b08702caaba.md, python/pyo3/Cargo.toml, python/pyo3/tests/test_pyo3_package.py, python/ruff.toml.
- 2026-12-07T20:38:29Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: docs/worker-notes/demand-14bca8b5fc4042dcb6801b08702caaba.md, python/pyo3/Cargo.toml, python/pyo3/tests/test_pyo3_package.py, python/ruff.toml.
- 2026-12-07T20:39:30Z launcher: no commit for 60 s; 366 s elapsed. Files changed so far: docs/worker-notes/demand-14bca8b5fc4042dcb6801b08702caaba.md, python/pyo3/Cargo.toml, python/pyo3/tests/test_pyo3_package.py, python/ruff.toml.
