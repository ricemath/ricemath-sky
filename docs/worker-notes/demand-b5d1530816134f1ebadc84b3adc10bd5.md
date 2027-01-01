I will inspect the existing batch implementation and the retained gate failures.
I will fix only missing coverage or lint issues within the task scope.
I will run focused batch, API report, and relevant lint checks; the factory runs the full gate.
Rust batch and API inventory tests pass; the retained C refactor and five validation omission reasons already exist. Checking C lint, Python lint, and native buffer execution next.
C clang-tidy and both scoped Ruff configurations pass. Re-running the Rust checks through mw-test and checking Refurb directly to distinguish source findings from the structured-report failure.
