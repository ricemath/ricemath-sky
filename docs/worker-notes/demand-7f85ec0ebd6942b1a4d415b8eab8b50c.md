Implement lint standard v1 from the assigned packet without changing formulas or public behavior.
Read the repository plan and provenance rules before inspecting lint configuration.
Check existing lint enforcement, add missing checks, and validate with the project gate.
Preserve Cargo.lock and generated fixture values; record exceptions in the lint baseline.
Initial checks pass; existing standard is largely present. Added Rust regression coverage for exact Ruff text, nested cfg_attr exceptions, marker counting, and malformed baselines before fixing the checker.
