# C library

See [the C API page](../docs/c-api.md) for the interface.

## Number types

The plain functions use `double`. Add `_f32` for `float` inputs and outputs;
structure results use corresponding structs ending in `_f32`. Calculations use
double precision and round once. A finite result outside the float range is an
error. For example, `rm_sky_illuminated_fraction_f32(0.0f, &value, NULL)` writes
`1.0f` and returns 0.

Add `_ratio` to supply each real input as `rm_ratio { int64_t num; int64_t den; }`.
A zero denominator is an error. Rounded forms return the plain double result.
The exact time conversions return a reduced `rm_ratio`; an exact result that
cannot fit its signed 64 bit fields is an error. For example,
`rm_sky_tt_from_ut1_ratio((rm_ratio){1, 2}, (rm_ratio){43200, 1}, &ratio, NULL)`
writes `{1, 1}` and returns 0.

Add `_i64` to supply each real input as `int64_t`; its result matches `_ratio`.
For example, `rm_sky_tt_from_ut1_i64(1, 86400, &ratio, NULL)` writes `{2, 1}`.
An `int32_t` enters this form without loss. This form is necessary because C
converts an `int64_t` to double silently, including integers above 2^53.
Rounded forms refuse integers that double cannot represent, including 2^53 + 1;
exact forms keep them when the result fits. Outputs remain unchanged on error.
For lunar shadow radii the forms write one `rm_sky_shadow_radii` result containing
`umbra` and `penumbra`.

The shared list in `docs/number-forms.tsv` controls which forms exist.
The [C number form omissions](../docs/c-number-form-gaps.md) names functions without a form and gives
each reason. Callers provide all storage; these forms allocate no memory.
