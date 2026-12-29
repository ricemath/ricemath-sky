I will inspect the existing Pyo3 stub and parity test, then fix the reported quote-style lint issues.
The prior implementation is on the declared base; this pass is narrowly scoped to the reported lint findings.
I will run the focused ruff check and the relevant Python parity test if its native build is available.
The stub already includes the previously requested declarations and parity checks; ruff flagged only single quotes in the __all__ literal.
I changed the __all__ entries to double quotes and will run focused ruff and parity checks now.
Ruff Q000 passed, and the isolated missing-name regression test passed. The full parity module was attempted but could not import the package from this checkout, so runtime checks fail at import time; no full gate was run per session instructions.
Final check: the stub's __all__ uses double quotes throughout; this pass is complete with the focused checks recorded above.
