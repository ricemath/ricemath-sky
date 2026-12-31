Continue the retained language parity implementation and resolve the reported changelog test failure.
Read repository instructions and inspect the current checker and release tests before editing.
Keep changes in task paths; run focused language parity and affected Rust checks.
The factory will run the full gate; this session must not run it.
Verified the checkout index is empty; CodeGraph returned no indexed code, so using direct reads.
Reproduced the failure: 45 Unreleased entries versus a fixed expected 44. Replaced the count with an exact comparison against frame and task-part bullets, retaining release-marker checks.
Checker self-test and normal mode passed (214 functions, 13 languages); Ruff and rustfmt passed. mw-test emitted an invalid multi-file Cargo command, so focused Rust tests now run directly. Gap-removal regression passed.
Focused Rust tests passed: release changelog 6/6 and parts 3/3. Shared C library built; --exports matched the headers. Clippy with warnings denied and diff whitespace checks passed; checking no-default-features next.
Final: replaced the brittle release bullet count with exact source-entry comparison. All three language gate steps and focused tests passed; full gate remains for factory as required. No push, publish, or manual git write performed.
