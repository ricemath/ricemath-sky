Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:348`, `quarter_code`, col 14 | Delete `-` in `_ => -1` | The core `Quarter` enum (`src/phases.rs`) has four variants and `quarter_code` matches each by name before the wildcard, so no valid value reaches the changed arm. |

The `#[non_exhaustive]` attribute on `Quarter` makes the wildcard arm necessary in the
C library crate. If the core crate adds a variant, examine this mutant again. No test
can kill the mutant, so this row adds no test file.

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:87`, `copy_text`, col 13 | Replace `end -= 1` with `end /= 1` | The changed loop has no limit when the cut is inside a UTF-8 character, because `end` does not change; the real loop always stops, because `end` decreases and index 0 is a character boundary. |

## Run

cargo-mutants 27.1.0, offline (`--cargo-arg=--offline`), with
`-p ricemath-sky-capi -f capi/src/lib.rs --no-shuffle -j 4`: 61 mutants, 50 caught,
9 unviable, 1 missed and 1 timeout (the two entries above).
