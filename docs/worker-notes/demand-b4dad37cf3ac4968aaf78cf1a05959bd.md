Implement solar local time and horizontal coordinates within the assigned file set.
Start with failing Rust replay tests and generate independent reference data.
Preserve shared modules and fixtures; finish with the declared gate.
Read the project rules and existing Sun/frame APIs; CodeGraph index has no symbols, so used direct reads.
Added failing replay/property tests; confirmed missing APIs. Implemented equations, wrapping, and argument-order validation.
Focused replay and property tests pass. Generated reference data with O/S agreement and float64 mirrors; now checking lint and the full gate.
- 2026-12-02T02:00:44Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/worker-notes/demand-b4dad37cf3ac4968aaf78cf1a05959bd.md, spec/sun_local.yaml, src/sun.rs, tests/data/sun_local.tsv, tests/sun_local.rs, tools/oracle/gen_sun_local.py.
Full gate passed, including no_std host tests and the microcontroller build; protected paths match base. Final replay and generator reproducibility checks complete the row.
