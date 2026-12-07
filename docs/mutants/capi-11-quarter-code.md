Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:348`, `quarter_code` | Delete `-` in `_ => -1` | `Quarter` in `src/phases.rs` has only the four variants `New`, `FirstQuarter`, `Full` and `LastQuarter`, and `quarter_code` matches each of them explicitly, so no valid value reaches the wildcard arm. |

The core enum is `#[non_exhaustive]`. This makes the wildcard arm necessary in the
downstream crate, but it adds no valid variant. To make an invalid discriminant is
undefined behavior, so no valid test can fail from this mutation alone. If the core
adds a variant, examine this mutant again.

The exported mapping of the four valid variants is already tested:
`quarter_search_at_lower_bound_clears_detail_for_every_phase` in
`capi/tests/mutants_9_quarter_code.rs` gets each quarter through
`rm_sky_next_moon_quarter` and compares the code and the time bits with the core.
Thus this row adds no test.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:87`, `copy_text` | `end -= 1` to `end /= 1` | The real loop moves back at most three bytes to a UTF-8 character boundary. With `/= 1` an index that is not on a boundary does not change, so the changed `while` loop has no limit. |

The production code does not change in this row. The unit tests
`copy_text_handles_empty_and_short_utf8_buffers` and
`detail_text_truncates_at_utf8_boundaries` in the `#[cfg(test)]` module of
`capi/src/lib.rs` cut text inside a multi-byte character; with the mutation they do
not stop, and cargo-mutants reports this as TIMEOUT, which is a caught fault.
