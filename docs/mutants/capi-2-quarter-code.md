Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:348`, `quarter_code`, col 14 | Delete `-` in `_ => -1` | The core `Quarter` enum has exactly four variants, all matched explicitly before the wildcard, so no valid value reaches the changed arm despite the enum's `non_exhaustive` annotation. |

Creating an invalid enum discriminant would be undefined behavior, not a valid
C API test; a future core variant would require reassessing this classification.
`every_reachable_quarter_matches_core_and_c_code` in
`capi/tests/mutants_2_quarter_code.rs` checks all four reachable codes via the
exported phase search, exact core time bits, and cleared success details.
`quarter_failures_preserve_output_and_identify_argument` checks invalid-input and
null-output precedence, exact numeric status, kind, name, detail fields, and
unchanged output bits.

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:87`, `copy_text`, col 13 | Replace `end -= 1` with `end /= 1` | The mutated loop has no terminating limit when truncation lands inside a UTF-8 character because division by one leaves `end` unchanged; the real loop decreases `end` to a character boundary in at most its initial value steps, with zero always a boundary. |

The existing `detail_text_truncates_at_utf8_boundaries` unit test exercises this
case; a timeout is the expected mutation result, rather than an equivalent
mutant. Production code is unchanged.

## Validation

Cargo-mutants 27.1.0 was run before and after the test additions, offline with
`-p ricemath-sky-capi -f capi/src/lib.rs --no-shuffle -j 2 -o target/mutants-capi-2`;
two workers honor the repository's CPU limit.
Both runs tested 57 mutants: 50 caught, 5 unviable, the single equivalent
`quarter_code` survivor above, and the single `copy_text` timeout above.
Both new integration tests pass together in 0.02 seconds.
The full `tools/gate.sh` exited 0 with final line `GATE GREEN`, using
`XDG_CACHE_HOME="$PWD/target/capi-2-cache"` and
`GOLANGCI_LINT_CACHE="$PWD/target/capi-2-cache/golangci-lint"` because the default
staticcheck cache directory is read-only in the test environment.
