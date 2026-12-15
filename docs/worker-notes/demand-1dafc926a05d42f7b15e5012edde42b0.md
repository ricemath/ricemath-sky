Read the plan and existing Ada ports before changing code.
Port the Moon and Sun functions within the row's size and file limits.
Write failing Ada tests first, then run focused checks and the project gate.
Record any scope left for a continuation if the row limit prevents completion.
The merged port contains all target packages; its body replay applies f64 tolerances to Float. Run the existing AUnit suite, then separate f32 bounds and verify error propagation.
Added converted-TT boundary regression checks before changing implementation. Existing body tests also need representable-input f32 replay and property bounds; f64 stays strict.
