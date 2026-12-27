I will inspect the C package manifest, workflow test commands, and existing workflow guard tests.
I will update platform commands so Cargo discovers all C integration tests and add a regression check for omissions.
I will account for `CARGO_TARGET_DIR` and run focused Rust checks in a fresh target directory.
