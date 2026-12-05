Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:348`, `quarter_code`, col 14 | Delete `-` from `_ => -1`, producing `_ => 1` | The four valid variants of `Quarter` in `src/phases.rs` each have an explicit match arm, so no valid value reaches the fallback. |

`Quarter` is non-exhaustive for downstream matching, but currently has only these four
variants. Creating an invalid enum discriminant is undefined behavior and cannot
provide a sound test of the fallback. Reassess this equivalent mutant if the core
adds a variant. `exported_quarter_codes_and_times_match_every_core_variant` in
`capi/tests/mutants_6_quarter_code.rs` checks all four codes through the exported
search and compares the returned time bits with the core result.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:87`, `copy_text`, col 13 | Replace `end -= 1` with `end /= 1` | There is no iteration limit: division by one leaves `end` unchanged, so a truncation inside a UTF-8 character loops forever. |

The original loop decreases `end` until a character boundary; zero is always a
boundary. This timeout indicates a fault in the mutated code, not the original.
Production code is unchanged.

Validation used cargo-mutants 27.1.0 with two jobs to follow the repository CPU
limit. The first complete scan tested 61 mutants: 50 caught, 9 unviable, 1 missed
(the equivalent fallback above), and 1 timeout (the unbounded mutation above).
The offline workspace tests passed; the new test took 0.02 seconds.
The repeated complete scan produced the same counts and locations.
The gate exited 0 and ended with `GATE GREEN` when run with
`XDG_CACHE_HOME="$PWD/target/gate-cache"`; its default staticcheck cache was
read-only. The existing gate reported `have: command not found` for its MATLAB
checks, which it skipped. No gate or production source was changed.
