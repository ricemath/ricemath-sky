Inspect repository rules and the sun-times test lint findings against the assigned base.
Fix only the reported test lint sites and matching baseline entries if they remain.
Run focused lint and sun-times checks; the full gate is deferred to the factory by the session rule.
Preserve numerical operations, fixtures, and public signatures.
Confirmed I001 and S603 on the base; central baselines have no entry. Changed process harness and removed S603 from the actual Python config; building the C library for focused parity tests.
