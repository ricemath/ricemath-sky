Implement the Python ctypes time and frame package within the assigned file scope.
Inspect the repository plan, provenance, current bindings, and C ABI before editing.
Start with focused tests, verify Python lint and tests, then run the project gate.
Keep fixtures and Cargo metadata unchanged; the launcher handles commits.
Existing bindings and Python gate steps are present; ruff passes, initial pytest collection fails because the C library has not been built. Building it before validating behavior and strengthening error tests.
Built the release C library and verified all 33 Python tests. Strengthened exact error-reason checks, split the C documentation example into its own test, and reduced redundant export and metadata code; running the full gate next.
