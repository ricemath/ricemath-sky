Inspect existing batch APIs and their Rust, C, and Python tests.
Add only missing batch behavior and per-function SIMD decisions.
Run focused checks only; the factory runs the full gate.
Tests written before implementation; selected five scalar-output table calls and documented SIMD decisions.
Rust bitwise tests pass for all required lengths and errors. C boundary and Python buffer adapter written; checking generation and lint next.
C library builds and clippy passes. Added Python buffer regression script, bibliography entries, and number-form exclusions for the f64 batch contract.
