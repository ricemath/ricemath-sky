Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:348`, `quarter_code` | Delete `-` in `_ => -1` | `Quarter` in `src/phases.rs` has only four valid variants and each is explicitly matched, so the wildcard cannot be reached by a valid value. |

The core enum's `#[non_exhaustive]` requires a downstream wildcard; it does not
create another valid variant. Fabricating an invalid discriminant would be
undefined behavior. A future core variant requires reassessing this equivalence.
No valid regression test can fail solely from this mutation.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:87`, `copy_text` | `end -= 1` to `end /= 1` | The original backs up at most three bytes to a UTF-8 boundary, but division by one leaves a non-boundary index unchanged and the mutated loop has no limit. |

Existing unit tests `copy_text_handles_empty_and_short_utf8_buffers` and
`detail_text_truncates_at_utf8_boundaries` exercise split-character truncation.
Production code is unchanged.

The new test in `capi/tests/mutants_9_quarter_code.rs`,
`quarter_search_at_lower_bound_clears_detail_for_every_phase`, starts exactly at
the lower model bound, covers every current quarter through the exported search,
compares output time bits with the core, and checks exact success status, kind,
kind name, and all detail fields after replacing deliberately dirty values.

Validation with cargo-mutants 27.1.0:

- Initial requested offline sweep: 61 tested in 4 minutes, 50 caught,
  9 unviable, 1 missed (the equivalent fallback above), and 1 timeout
  (the unbounded `copy_text` mutation above, 70-second test limit).
- Workspace tests passed; the new test took 0.02 seconds in that run.
- Focused test and clippy passed; formatting checks passed.
- Repeated requested offline sweep with the new test: 61 tested in 4 minutes,
  50 caught, 9 unviable, 1 missed (the same equivalent fallback), and 1 timeout
  (the same unbounded `copy_text` mutation, 102-second test limit); exit 3.

Both sweeps exit 3 because they report the equivalent mutant as MISSED.

`tools/gate.sh` exited 0 with final line `GATE GREEN` after setting temporary
writable `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` directories; the first run
stopped at staticcheck's read-only default cache. No gate code changed.
The MATLAB section printed `have: command not found` and skipped guarded
lint/build/test commands, so this run does not validate MATLAB execution.
