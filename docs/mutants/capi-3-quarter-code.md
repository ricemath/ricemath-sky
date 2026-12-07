Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:348`, `quarter_code` | Delete `-` in `_ => -1`, yielding `_ => 1` | `Quarter` currently has exactly four valid variants (`src/phases.rs`), all matched explicitly before the fallback, so no valid value reaches the changed arm. |

The enum is non-exhaustive for downstream compatibility; this does not create an
additional runtime variant. Constructing an invalid enum discriminant would be
undefined behavior, not a valid regression test. Reassess this equivalence if the
core enum gains a variant.

`capi/tests/mutants_3_quarter_code.rs` checks every current variant's conversion
and exercises the exported `rm_sky_next_moon_quarter` across consecutive phases,
checking exact codes and time bits against the core result.

| Timeout location | Mutation | Termination analysis |
|---|---|---|
| `capi/src/lib.rs:87`, `copy_text` | Replace `end -= 1` with `end /= 1` | Division by one leaves `end` unchanged, so truncation inside a UTF-8 character repeats the boundary check forever without an iteration limit. |

The original loop terminates: each iteration decreases `end`, and zero is always
a character boundary. The existing `detail_text_truncates_at_utf8_boundaries`
test reaches the nonterminating mutant using a truncated multibyte character.
Production code is unchanged, as required by this row.

Validation uses cargo-mutants 27.1.0, offline, with `--no-shuffle` and
`-j 2` to follow the repository's CPU limit. Both full runs tested 61
mutants: 50 caught, 9 unviable, 1 missed (the equivalent fallback above), and
1 timeout (the nonterminating mutation above). Exit status 3 reflects the
reported survivor and timeout.

Both new tests pass in 0.01 seconds, including without default features; focused
clippy passes with warnings denied. The full workspace tests pass in the gate.
The unchanged `tools/gate.sh` exits 0 with final line `GATE GREEN` when
`XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` point under `target/`; the default
staticcheck cache is read-only in this environment. The gate reports an undefined
`have` helper in its MATLAB stages and skips those optional lint/build checks.
