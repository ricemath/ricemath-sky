I will inspect the C package manifest, workflow test commands, and existing workflow guard tests.
I will update platform commands so Cargo discovers all C integration tests and add a regression check for omissions.
I will account for `CARGO_TARGET_DIR` and run focused Rust checks in a fresh target directory.
Focused validation passed: cargo fmt --all --check and release_ci_package (4 tests) in /tmp/sky-jobs-c-target.
Full native-equivalent C package suite passed in /tmp/sky-jobs-c-target, including sun_times (5 tests); workflow execution is unavailable offline.
The entire gate was intentionally not run because task instructions say it exceeds the session budget; final check is diff --check.
