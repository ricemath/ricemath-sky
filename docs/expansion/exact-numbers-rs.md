# Exact numbers in Rust

The owner rule of 2026-12-24 keeps exact arithmetic exact until one conversion to
its float type. An exact number has no measurement in it: an integer, a fraction
of integers in a formula, a number defined by a standard, or a mathematical
constant such as pi or ln 10.

Parts of the rule:

- a. Write a fraction as two integers and one division in the float type:
  `1.0 / 3.0`, never rounded decimal text `0.3333333333333333`.
- b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes `3/2`.
- c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and
  `cbrt` for `1/3`. For another fixed `p/q`, use `pow` with one constant.
- e. Use `core::f64::consts` or `core::f32::consts` for a mathematical constant,
  or one constant with 17 significant digits and its exact formula in a comment.
  Write every digit of a number defined by a standard. This rule does not
  authorize reading a source excluded by the repository provenance rules.
- f. Write a power of ten as `1eN` with nonnegative `N`. Divide for a negative
  power, for example `x / 1e7`.
- g. A measured, fitted or chosen number is not exact. Write it as its source
  prints it and mark it `cited`.

## What the check enforces

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory
regression cases, and `python3 -I tools/check_exact_numbers.py` for the scope.
The gate runs both in that order. The scope is `tools/exact_scope.txt`, with one
repository-relative file path per line. A missing file fails the check.

The check reads Rust code before a line containing only `#[cfg(test)]` (apart
from surrounding whitespace). It skips comments, including nested block
comments, strings, raw strings and character literals. Lifetimes remain code.
It recognizes decimal literals with dots, exponents or float suffixes, including
underscores. Integers, base-prefixed literals, tuple indices, ranges and integer
method calls are excluded.

A decimal value passes when its reduced denominator is one or a power of two.
The denominator is computed with exact integer arithmetic, without converting
the value to a binary float. An unmarked inexact literal produces exit code 1
and `<file>:<line>: literal <literal> is not exact; use a fraction or mark`.
Success prints `check_exact_numbers: ok`.

These marks must start the contents of a `//` comment, after whitespace:

| Mark | Permitted use |
| --- | --- |
| `// cited: <source>` | Measured, fitted or chosen numbers on this line, citing their documentation. |
| `// cited-begin: <source>` through `// cited-end` | A region of measured, fitted or chosen numbers. |
| `// exact-ok: <reason>` | A tolerance or algorithm limit on this line; never a formula coefficient. |
| `// exact-ok-begin: <reason>` through `// exact-ok-end` | Only a table of mathematical constants; give its formula or generator. |

A start mark with no text after the colon fails, even when there is no literal.
A mark embedded in another comment, such as `// note: cited: x`, grants no
exception. The checker validates decimal tokens and mark syntax; authors and
reviewers must also enforce the arithmetic transformations and permitted mark
purposes above. It does not infer a number's source or simplify expressions.

## Initial scope and deferred files

The initial scope contains **8** hand-written Rust files:

- `src/error.rs`
- `src/lib.rs`
- `src/math.rs`
- `src/number.rs`
- `src/parallax.rs`
- `src/riseset.rs`
- `src/sun_events.rs`
- `src/whole_task.rs`

Generated files are excluded: paths with a `generated` folder, or files whose
first comment identifies a tool as their writer. No generated source is added
to this initial scope. A task adding a source file with new functions adds its
path to the scope.

The other **12** hand-written files contain **237** refused literals. They are
left unchanged and outside the scope for later tasks:

| File | Refused literals |
| --- | ---: |
| `src/constants.rs` | 3 |
| `src/constellations.rs` | 2 |
| `src/frames.rs` | 77 |
| `src/illumination.rs` | 1 |
| `src/moon.rs` | 46 |
| `src/moon_events.rs` | 4 |
| `src/phases.rs` | 13 |
| `src/planet_events.rs` | 2 |
| `src/refraction.rs` | 10 |
| `src/sun.rs` | 50 |
| `src/time.rs` | 26 |
| `src/uncertain.rs` | 3 |

This check changes no existing number, result bit or public name.
