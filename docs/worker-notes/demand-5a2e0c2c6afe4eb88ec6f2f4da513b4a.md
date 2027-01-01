Repair the reported Python batch typing and test complexity findings.
Keep the existing batch API and scalar bit equivalence unchanged.
Use focused Python lint and batch tests; do not run the full gate.
Review the existing batch documentation and Rust tests for acceptance evidence.
Existing batch implementation and SIMD decisions are present. CodeGraph reports an empty index, so inspected only named source files; will repair annotations and split Python buffer tests without weakening checks.
Pyright and Ruff now pass for the repaired files. Split the oversized buffer test into four explicit checks. mw-test selected zero tests because this checkout selects Rust tests; next run the named Python module directly and the Rust batch target.
