I will split the language gap list into one file per language to avoid shared-line conflicts.
I will preserve and compare the complete set of language/function pairs during migration.
I will extend focused regression tests for strict validation, selective writes, and git merges.
I will run the affected gate checks; the full gate is reserved for the factory by this packet.
The new temporary-tree regression test fails against the old single-file writer; implementing per-language reads and selective shrinking writes next.
Migration comparison passed: exactly 1495 pairs preserved in 12 language files. Self-test (including a real temporary git merge) and normal parity check pass.
Per-language migration, strict validation, selective writes, and temporary git merge pass; ruff passes without exceptions. mw-test treated the Python self-test path as a Rust filter and collected zero tests, so a focused Rust integration test will expose the existing self-test to that runner.
The mw-test wrapper produced an invalid cargo command with unrelated Python paths. Running cargo's explicit language_parity target instead. Documentation checks, parts check, and ruff pass; export comparison needs the C library built first.
Both Rust integration tests pass in under two seconds; clippy and rustfmt pass. All three affected language gate commands pass after building the C library. The broader basics check reports an unrelated existing README bibliography link; it is outside this change.
Final verification: migration preserved 1495 original pairs; --write preserves every unchanged file's bytes and modification time. Both Rust tests, all language gate commands, ruff, clippy, rustfmt, table/user-text checks, parts check, and diff whitespace check pass. Full gate remains for the factory as required; no task implementation remains.
