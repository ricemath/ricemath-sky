Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:348`, `quarter_code` | Delete `-` in `_ => -1` | `Quarter` in `src/phases.rs` has only the four variants `New`, `FirstQuarter`, `Full` and `LastQuarter`, and `quarter_code` matches each of them by name on lines 344 to 347, so no valid value reaches the wildcard arm. |

The core enum has `#[non_exhaustive]` (`src/phases.rs:48`). This attribute makes the
wildcard arm necessary in the downstream crate, but it adds no variant. To make a
`Quarter` value with an invalid discriminant is undefined behavior, so no valid test can
tell this mutant from the real code. If the core crate adds a variant, examine this
mutant again.

The exported mapping of the four valid variants already has tests: for example
`quarter_search_at_lower_bound_clears_detail_for_every_phase` in
`capi/tests/mutants_9_quarter_code.rs` gets each quarter through
`rm_sky_next_moon_quarter` and compares the code and the time bits with the core
result. Thus this row adds no new test file.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:87`, `copy_text` | `end -= 1` to `end /= 1` | The real loop moves back at most three bytes to a UTF-8 character boundary, and index 0 is always a boundary; with `/= 1` an index that is not on a boundary does not change, so the changed `while` loop has no limit. |

The production code does not change in this row: the unbounded loop occurs only in the
mutated code, not in the real code. The unit tests
`copy_text_handles_empty_and_short_utf8_buffers` and
`detail_text_truncates_at_utf8_boundaries` in the `#[cfg(test)]` module of
`capi/src/lib.rs` cut text inside a multi-byte character. With the mutation they do
not stop, and cargo-mutants reports a TIMEOUT, which counts as a caught fault.
