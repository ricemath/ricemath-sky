Repair the reported Python batch typing and test complexity findings.
Keep the existing batch API and scalar bit equivalence unchanged.
Use focused Python lint and batch tests; do not run the full gate.
Review the existing batch documentation and Rust tests for acceptance evidence.
Existing batch implementation and SIMD decisions are present. CodeGraph reports an empty index, so inspected only named source files; will repair annotations and split Python buffer tests without weakening checks.
Pyright and Ruff now pass for the repaired files. Split the oversized buffer test into four explicit checks. mw-test selected zero tests because this checkout selects Rust tests; next run the named Python module directly and the Rust batch target.
Direct Python batch execution succeeded; pytest reports 4 passed in 0.17 seconds and Rust batch reports 2 passed. Whole Python Ruff check and formatting pass. Vulture no longer reports the batch test class; only existing unrelated package findings remain. Refurb reports no findings on repaired batch files.
C batch gate step and no_std Rust batch tests pass. Broader Python collection exposed the task-added tests package initializer breaking existing sibling imports; removed that initializer and marked the standalone batch test as a script, preserving the original test discovery model.
After restoring standalone test discovery, the focused batch, frame, position, callback, and retained-error tests report 4417 passed in 3.72 seconds. Pyright and Refurb pass; set the batch script executable to satisfy Ruff's shebang check. Final verification will recheck lint, formatting, and the C/Python batch gate step.
