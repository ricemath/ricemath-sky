Post-check repair: inspect the Sun-local generator and reuse existing oracle helpers.
Fix lint findings and reduce helper count without changing generated values.
Run focused Sun-local tests and the declared project gate.
Reused oracle wrap_pi and mpmath context; vectorized route X and consolidated serialization to reduce generator from five functions to two. Checking lint and replay next.
All four requested Python checks pass. Regeneration preserves every O value, argument, error and tolerance; 72 X values differ from vectorized arithmetic. Focused Rust tests passed; running full gate on regenerated data.
Final: generator reduced from five functions to two (three removed); Ruff, Pyright, Vulture and Refurb pass. All 212 generated replay rows pass, including std/no_std tests; tools/gate.sh ended GATE GREEN. Protected source and existing oracle files were not edited.
