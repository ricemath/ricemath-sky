I will inspect the C release workflow and its existing workflow contract tests to identify why later C tests are omitted.
I will update the platform jobs to run the complete C package test suite and add a regression check for test-file coverage.
I will run the focused workflow checks and the native C package tests in a separate target directory.
The workflow cannot be started from this offline session, so I will report that limit with the test results.
- 2026-12-27T02:15:17Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/release-ci.yml, capi/tests/release_ci_package.rs, docs/worker-notes/demand-e21915fc5c094aaea9e3e6cd9c3125cf.md.
I found and fixed hard-coded static-library paths in C integration tests so they follow CARGO_TARGET_DIR; formatting passed after applying rustfmt. The focused offline C package suite is compiling in /tmp/sky-capi-release-ci-target; next I will inspect its result and the final diff.
Final checks passed: the full C package suite, the workflow coverage test, formatting, whitespace validation, and the native smoke command all succeeded with /tmp/sky-capi-release-ci-target. The release workflow itself was not started because this run is offline; the full repository gate was not run because the task budget instructions prohibit it.
