Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:348`, `quarter_code` | Delete `-` in `_ => -1` | `Quarter` in `src/phases.rs` has exactly four variants, each explicitly matched before the wildcard, so no valid value can reach the changed fallback. |

`#[non_exhaustive]` requires a downstream wildcard but introduces no additional
valid discriminant. Constructing an invalid enum value would be undefined behavior,
not a valid test. Existing quarter conversion and exported search tests cover all
four reachable codes. A future enum variant would require reassessment.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:87`, `copy_text` | `end -= 1` to `end /= 1` | The original loop reaches a UTF-8 boundary in at most three decrements, but division by one leaves `end` unchanged and gives an unbounded loop when truncation splits a character. |

Existing unit tests `copy_text_handles_empty_and_short_utf8_buffers` and
`detail_text_truncates_at_utf8_boundaries` exercise that timeout condition.
No production code is changed. The new integration tests cover exact C status,
kind, kind name, detail, preserved output bits, terminal model dates, and null
output precedence against an invalid date. Core errors supply expected detail.

Validation with cargo-mutants 27.1.0:

- Initial requested offline sweep: 61 tested, 50 caught, 9 unviable,
  1 missed (`quarter_code`, equivalent above), 1 timeout (`copy_text`, above).
  The automatically selected test timeout was 53 seconds.
- Repeat requested offline sweep with the new tests: 61 tested, 50 caught,
  9 unviable, 1 missed (the same equivalent fallback), 1 timeout (the same
  unbounded `copy_text` mutation); the test timeout was 56 seconds.

Both sweeps exit 3 because the equivalent fallback is reported as MISSED.
`cargo test --offline --locked -j 2 --workspace` and C API clippy passed.
Both new tests passed in 0.00 seconds with and without default features.

`tools/gate.sh` exited 0 with final line `GATE GREEN`, using writable temporary
`XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE` directories. Its MATLAB section printed
`have: command not found` and skipped guarded lint/build/test commands; MATLAB
execution is therefore not validated by this run. No gate file was changed.
