Continue the existing plain API pinning implementation and resolve retained review findings.
Read the repository plan and provenance before changing code.
Remove lint exceptions by correcting the affected tests and oracle code within task scope.
Run focused checks and the declared full gate, preserving library behavior and generated-data rules.
Reproduced the lint exception and 41 Ruff findings; replaced the narrowing cast with exact-decimal parsing and cleaned the oracle types, closures and formatting without baseline edits. Named documentation files are absent on this head, so their deletion is preserved.
Focused plain API tests pass (3 passed, 1 intentional generator ignored, 0.01 s); strict Ruff and lint-standard checks pass with zero Rust baseline exceptions. Oracle execution succeeds with unchanged printed values; full gate is now running.
Full gate has passed prerequisites, fixture integrity, specs, page checks, Rust formatting, Clippy and both lint-standard checks; continuing through C and other binding validation.
