Mutants not caught before this row: 2; killed by this row: 1; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| capi/src/lib.rs line 348 (quarter_code), col 14 | delete `-` in `_ => -1` | The arm covers only a `Quarter` variant that the core crate does not have (the enum is non-exhaustive and the four known variants have their own arms), so no input reaches it. |

Killed: `rm_sky_error_kind` replaced with `1`, by `kind_is_low_byte_for_every_code` in `capi/tests/mutants_1_error_kind.rs`.

## Timeout

`copy_text` line 87, col 13, `-=` to `/=`: `end /= 1` never changes `end`. If `end` is inside a multi-byte character, the `while !text.is_char_boundary(end)` loop has no limit and does not stop. With the real code `end` falls by 1 per step and stops at 0, which is always a boundary. The texts that reach `copy_text` are static ASCII strings of the library, so the real code never cuts a multi-byte character. No code change in this row.
