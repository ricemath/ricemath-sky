# demand-14bca8b5 worker notes
- Goal: make tools/gate.sh green for the pyo3 row.
- Review findings: check_lints rejects python/pyo3/Cargo.toml own [lints.*] tables and a noqa in the pyo3 test.
- Plan: read tools/lint check_lints, adapt the manifest/test, rerun gate.
- Moved pyo3 lint tables to [workspace.lints.*] + [lints] workspace=true; noqa -> python/ruff.toml per-file ignores; check_lints ok. Next: full gate.
