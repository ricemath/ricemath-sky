# Table calls and SIMD candidates

The batch module selects five scalar `f64` functions for tables of timestamps
and lunar phase angles. These common table columns have one numeric result per
row. Structured position results and event searches remain scalar APIs in this
change. No SIMD kernel is implemented, and no speed measurement was made.

| Scalar function (batch suffix `_batch`) | Why selected | SIMD candidate | Reason |
| --- | --- | --- | --- |
| `mean_obliquity` | Obliquity column for a TT timestamp table | Yes | A fixed polynomial uses subtraction, multiplication and addition after range checks. |
| `greenwich_mean_sidereal_time` | Greenwich star-time column for UT1 timestamps | No | The scalar path uses floor and remainder for angle reduction, beyond the fixed arithmetic candidate rule. |
| `illuminated_fraction` | Bright fraction column for phase angles | No | The scalar path calls cosine. |
| `tt_from_ut1` | Convert each UT1 timestamp with its measured delta T | Yes | Division by a constant and addition after input checks. |
| `ut1_from_tt` | Convert each TT timestamp with its measured delta T | Yes | Division by a constant and subtraction after input checks. |

These are arithmetic candidates, not measured performance claims. Validation,
error handling, and bit identity still constrain any future SIMD implementation.
The scalar function defines every output bit: no fused multiply-add or reordered
sum is allowed. Batch calls currently invoke that scalar function directly.

## Rust

Use `ricemath_sky::batch::<name>_batch`. Each scalar input becomes an `&[f64]`;
the final argument is `&mut [f64]`. All lengths must match, including empty
slices. A length error leaves output unchanged. Every failing row is written as
canonical `f64::NAN`; valid rows are still evaluated. The returned
`BatchError::Element` gives the first failing index and its original scalar error.
No memory is allocated, and the core supports `no_std`.

## C and Python

The C calls are `rm_sky_<name>_batch`, with a pointer and length for each input
and output. Null pointers are accepted only for empty arrays. Inputs and output
must not overlap, and detail must be separate. The error detail carries the first
failing row index, or expected and found lengths. Element failures still fill
all outputs; length and pointer failures leave output unchanged.

Python exposes `<name>_batch` with one buffer per input and a final writable
output buffer. Buffers contain native doubles; strided buffers are supported
through temporary contiguous storage. The native C call evaluates the entire
table. Element errors raise the ordinary scalar exception with an `index`
attribute after copying all results into the caller's output buffer.
