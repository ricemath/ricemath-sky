I will inspect the repository rules and the named Python lint regression test.
I will fix the reported implicit namespace package failure with the smallest scoped change.
I will run the affected Rust test and Python gate checks, without running the full gate.
I will record the commands and outcomes here and leave the final files ready for factory validation.
Reproduced INP001 with the exact Python lint configuration; added script metadata matching neighboring standalone tests, preserving all lint rules and package structure.
Python lint now passes with an unusable Ruff cache and all 41 Python files pass format checking. The first mw-test invocation dropped the separate jobs value; retrying with CARGO_BUILD_JOBS=2.
The focused Rust regression suite is running through mw-test with two build jobs. Building only the C binding needed to execute the worked Python examples against the real library.
