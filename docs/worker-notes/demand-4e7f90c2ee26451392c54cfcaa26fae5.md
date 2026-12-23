Continue the existing plain API pinning implementation and resolve retained review findings.
Read the repository plan and provenance before changing code.
Remove lint exceptions by correcting the affected tests and oracle code within task scope.
Run focused checks and the declared full gate, preserving library behavior and generated-data rules.
Reproduced the lint exception and 41 Ruff findings; replaced the narrowing cast with exact-decimal parsing and cleaned the oracle types, closures and formatting without baseline edits. Named documentation files are absent on this head, so their deletion is preserved.
