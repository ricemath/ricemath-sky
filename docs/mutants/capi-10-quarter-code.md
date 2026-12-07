Not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:348`, `quarter_code` | Delete `-` in `_ => -1` | `Quarter` in `src/phases.rs` has only four variants and each is matched explicitly, so the wildcard arm cannot be reached by a valid value. |

The core enum is `#[non_exhaustive]`, which forces a downstream wildcard but adds no
valid variant. Building an invalid discriminant would be undefined behavior, so no
valid test can fail from this mutation alone. A new core variant needs a new review.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:87`, `copy_text` | `end -= 1` to `end /= 1` | The original backs up at most three bytes to a UTF-8 boundary. With `/= 1` a non-boundary index never changes, so the mutated `while` loop has no limit. Production code is unchanged. |

Existing unit tests `copy_text_handles_empty_and_short_utf8_buffers` and
`detail_text_truncates_at_utf8_boundaries` cover truncation inside a multi-byte character.

No test was added: the one mutant is equivalent. The mutation sweep and `tools/gate.sh`
were not re-run in this session.
