Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:348`, `quarter_code` | Delete `-` in `_ => -1` | The current `Quarter` enum in `src/phases.rs` has exactly four variants, all matched explicitly before the wildcard, so no valid value can reach the changed fallback. |

`#[non_exhaustive]` requires downstream wildcard handling but adds no enum
variant; fabricating an invalid discriminant would be undefined behavior and
cannot provide a valid regression test. A future core variant would require a
new audit. Existing `capi/tests/mutants_2_quarter_code.rs` exercises all four
reachable codes through `rm_sky_next_moon_quarter` and compares TT result bits
with the core.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:87`, `copy_text` | `end -= 1` to `end /= 1` | The original loop decreases `end` to a UTF-8 boundary in at most three steps, but the mutation leaves `end` unchanged and has no iteration limit when truncation splits a character. |

The added unit test
`tests::copy_text_handles_empty_and_short_utf8_buffers` covers empty buffers,
the one-byte terminator-only buffer, truncation inside each byte of a four-byte
character, and an exact fit before the final nul. It uses the private helper
because exported astronomy functions cannot accept arbitrary error text.
Existing detail-text tests already exercise this timeout at C detail capacity.
Production code is unchanged; the unbounded loop is introduced by the mutation,
not present in the original decrementing implementation.

Validation with cargo-mutants 27.1.0, using the requested offline command twice:

- First sweep: 61 tested, 50 caught, 9 unviable, 2 timeouts; these were
  `copy_text` and the equivalent `quarter_code` fallback (53-second test limit).
- Repeat sweep with the new test: 61 tested, 50 caught, 9 unviable,
  1 missed (`quarter_code`, listed as equivalent above), 1 timeout (`copy_text`,
  138-second test limit).

The first sweep's quarter timeout changes no loop: `quarter_code` contains
only a match and returns immediately for every valid variant; the repeat sweep
completed that mutant as MISSED, consistent with equivalence.
The new test passes in 0.00 seconds with and without default features.

`tools/gate.sh` exited 0 with final line `GATE GREEN` after redirecting
`XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` to writable task caches under `/tmp`.
The initial gate attempt stopped at a read-only staticcheck cache; no gate file
was changed. The successful run's existing MATLAB section printed
`have: command not found` and skipped its guarded lint/build/test commands.
