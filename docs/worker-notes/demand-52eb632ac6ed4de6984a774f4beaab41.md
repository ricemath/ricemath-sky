I will inspect the repository rules and the named Python lint regression test.
I will fix the reported implicit namespace package failure with the smallest scoped change.
I will run the affected Rust test and Python gate checks, without running the full gate.
I will record the commands and outcomes here and leave the final files ready for factory validation.
Reproduced INP001 with the exact Python lint configuration; added script metadata matching neighboring standalone tests, preserving all lint rules and package structure.
Python lint now passes with an unusable Ruff cache and all 41 Python files pass format checking. The first mw-test invocation dropped the separate jobs value; retrying with CARGO_BUILD_JOBS=2.
The focused Rust regression suite is running through mw-test with two build jobs. Building only the C binding needed to execute the worked Python examples against the real library.
The C binding build passed and the worked-examples Python test passed (1 test, 0.11 s). mw-test treated the Rust path as a filter and collected zero tests; retrying with explicit cargo test targets to ensure the regression actually runs.
Final validation: cargo test --offline --locked -j 2 --test refactory_formulas_check_specs --test worked_examples passed all 10 tests, including the named cache regression; Python examples passed 1 test; Python lint and format checks passed. Only four script metadata comment lines changed in source. Full gate intentionally left to factory validation as required.
