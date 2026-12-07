Previously not caught: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:348`, `quarter_code`, col 14 | Delete `-` in `_ => -1`, yielding `_ => 1` | `Quarter` in `src/phases.rs` has four variants, each with its own match arm, so no value of the type reaches the fallback arm. |

Making a value outside the four variants is undefined behavior, so no test can reach the arm.
Reassess if the core enum gains a variant. Tests in `capi/tests/mutants_5_quarter_code.rs`
check the exact code of each current variant.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:87`, `copy_text`, col 13 | Replace `end -= 1` with `end /= 1` | No limit stops the mutated loop: `end` does not change inside a multi-byte character, so the loop does not end. |

In the real code `end` decreases each pass and stops at a character boundary; zero is always one.
This is a hang only in the mutated code. The real code is correct and is not changed in this row.
