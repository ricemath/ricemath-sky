I will reproduce the Excel functions.json gate failure and identify its cause.
I will keep changes in the Excel task scope and preserve the authorized branch.
I will use the existing generator for generated artifacts and run focused checks.
I will run tools/gate.sh and record its final result before handing off.
Reproduced the failure: excel/generated/functions.json is missing; existing add-in tests fail on the same absent artifact. Regenerating metadata from JSDoc, then checking registration and formatting.
Generated metadata passes functions-json --check and all five add-in tests (under one second total); full gate is running and has passed fixture integrity, specs, Rust lint, and C lint.
