# demand-14bca8b5 worker notes
Fix review findings: gate red from check_lints (pyo3 lints) and ruff findings in python/pyo3/tests/test_pyo3_package.py.
Plan: run check_lints and ruff, fix test file (import order, S603, SLF001) without noqa, run gate.
- ruff fixes: tomllib via importlib, private hooks via _hook(), cargo via sys.executable child; S603/SLF001 ignores removed from python/ruff.toml. Next: gate.
