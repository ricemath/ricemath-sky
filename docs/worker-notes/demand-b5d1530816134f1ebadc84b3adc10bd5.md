Continue the existing batch implementation and resolve the retained review findings.
Read repository rules and inspect the C batch tests and validation-report coverage.
Use focused tests and affected gate checks; the full gate is reserved for factory verification.
Preserve scalar bit equivalence, the public API, and the existing language gap policy.
Initial focused Rust tests passed: all seven api_names checks and both batch bit/error tests. Retained C fixes are present; checking C lint, buffer bindings, and Python lint before deciding whether any source fix remains.
