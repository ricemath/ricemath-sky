Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:348`, `quarter_code`, col 14 | Delete `-` in `_ => -1`, yielding `_ => 1` | `Quarter` in `src/phases.rs` has exactly four valid variants and each has an explicit match arm, so no valid value reaches the fallback. |

The non-exhaustive annotation permits future variants; it does not create another
current value. Fabricating an invalid discriminant is undefined behavior, not a
valid test. Reassess equivalence if the core enum gains a variant. Existing tests
in `capi/tests/mutants_3_quarter_code.rs` cover every valid conversion and compare
exported search results with the core crate.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:87`, `copy_text`, col 13 | Replace `end -= 1` with `end /= 1` | Division by one leaves `end` unchanged inside a UTF-8 character, so the mutated loop has no limit that stops it. |

The real loop decreases `end` each iteration and terminates at a character
boundary, with zero always a boundary. The existing UTF-8 truncation test already
exercises the timeout. The new tests in `capi/tests/mutants_4_quarter_code.rs`
check four-byte character truncation and exact-capacity preservation through
`fault_of(...).detail()`, including final nuls, zero padding, numeric fields,
status, kind and exported kind name. They use core errors directly; no astronomy
formula or fixture is copied. Production code is unchanged.

Validation uses cargo-mutants 27.1.0 offline with `--no-shuffle` and `-j 2`
to honor the repository CPU limit. Both full runs tested 61 mutants each:
50 caught, 9 unviable, 1 missed (the equivalent fallback above), and 1 timeout
(the nonterminating copy above). Exit status 3 reflects the survivor and timeout.

An isolated `copy_text` mutation run using only the new integration test file
caught all three terminating mutations and reproduced the division-by-one
timeout with a five-second mutation timeout. Both new tests pass together in
0.00 seconds, including without default features; focused clippy and rustfmt pass.

The unchanged `tools/gate.sh` exited 0 with final line `GATE GREEN`, including
workspace tests. `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` were directed under
`target/` because the default cache location is read-only. The gate reported an
undefined `have` helper in its MATLAB stages, so those optional lint/build/test
checks did not execute; this row does not change the gate.
