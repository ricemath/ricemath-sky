Implement solar local time and horizontal coordinates within the assigned file set.
Start with failing Rust replay tests and generate independent reference data.
Preserve shared modules and fixtures; finish with the declared gate.
Read the project rules and existing Sun/frame APIs; CodeGraph index has no symbols, so used direct reads.
Added failing replay/property tests; confirmed missing APIs. Implemented equations, wrapping, and argument-order validation.
Focused replay and property tests pass. Generated reference data with O/S agreement and float64 mirrors; now checking lint and the full gate.
