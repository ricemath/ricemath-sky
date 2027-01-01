Continue the existing batch implementation and resolve retained gate findings.
Read the repository plan and rules, then inspect C batch tests and validation-report coverage.
Run focused tests and applicable lint/report checks; the full gate is reserved for the factory.
Preserve scalar bit equality, the existing batch API, and benchmark decisions.
The C test fixes are already present; the five batch APIs still lack validation-report omission reasons. Started the existing api_names and batch tests before editing; next add precise documentation and run C lint.
Added five validation-report omission reasons referencing the existing scalar-bit and error tests, and updated the batch changelog. Focused clang-tidy passes for capi/tests/batch.c; running Rust checks through mw-test and building the C boundary for buffer checks.
Confirmed the original api_names failure before the edit. GCC strict analysis, cppcheck, bibliography, specs, and batch-header checks pass. mw-test automatic selection added unrelated Python paths; retrying with --full to preserve only the two named Rust test files.
