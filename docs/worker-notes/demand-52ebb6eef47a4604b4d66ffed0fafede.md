Continue the retained C API mutation-test implementation and resolve the reported gate failure.
Read the repository plan, provenance rules, C API documentation, and retained tests first.
Apply only the authorized formatting fix to the named Perl FFI file if still needed.
Validate the focused C API tests and tools/gate.sh; preserve the task scope and product logic.
The retained tests cover the reported error-kind survivor and document the equivalent quarter fallback and unbounded copy_text mutant. Perltidy initially lacked its module search path; using the gate's PERL5LIB fixed invocation and formatted only FFI.pm. Focused tests started; next run the unchanged gate.
Focused mutants_1_error_kind tests: 3 passed in 0.00 seconds. The FFI.pm diff contains only perltidy layout and statement terminators; formatter idempotence and git diff --check pass. The full gate has reached clippy.
The gate passed formatting, clippy, repository lint, C lint, JavaScript/Python/shell checks and is now building workspace tests. No further source edits are needed so far.
Workspace test compilation is still running without a reported failure; waiting for the gate rather than changing any additional files.
Workspace tests and doctests passed, and the validation report matches. The gate is now in the no_std host test stage; no review finding remains in the code.
No_std test compilation continues without a test failure. Retained source and mutation documentation remain unchanged; only the authorized Perl formatting fix and these required notes differ.
No_std host tests and doctests passed, as did documentation warnings-as-errors. The gate now checks microcontroller builds and the language bindings before reaching the repaired Perl formatter step.
Final: the gate passed C smoke (364 checks), microcontroller builds and WebAssembly replay (3484 equal-bit rows), then failed at Go compilation because the device is full. Further commands and note appends are blocked by sandbox mount creation failing with the same disk error. The formatting fix and focused tests are complete; a full gate rerun needs available disk space.
