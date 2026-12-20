# X04: constellation lookup

Status on 2026-12-15: a search of `src/` found no constellation lookup. It is **built** in
`src/constellations.rs` (module `ricemath_sky::constellations`), without a boundary table. Python
(ctypes and pyo3), C, wasm and Go bind the two functions. `PLAN.md` lists constellation lookup as
"later, not in 0.1"; no recorded decision forbids it.

## Functions

| Item | State |
|---|---|
| lookup of a direction of any epoch in boundary rows | built: `constellation_at` |
| lookup of a B1875.0 direction in boundary rows | built: `constellation_at_b1875` |
| built-in IAU boundary table | left out: no table with a clear licence (see below) |
| full constellation names | left out: they belong with the table |

```rust
pub fn constellation_at(right_ascension: f64, declination: f64, jd_tt: f64,
    boundaries: &[ConstellationBoundary]) -> Result<Option<[u8; 3]>, Error>

pub fn constellation_at_b1875(right_ascension: f64, declination: f64,
    boundaries: &[ConstellationBoundary]) -> Result<Option<[u8; 3]>, Error>
```

Types and constants: `ConstellationBoundary { ra_low, ra_high, dec_low, abbreviation }`, `JD_B1875`.

Units: radians, TT Julian days. `jd_tt` is the epoch of the mean equinox of the input, within
365250 days of J2000.0. Rows are in the B1875.0 frame, ordered by non-increasing `dec_low`; the first
row with `ra_low <= ra < ra_high` and `dec >= dec_low` wins; no row gives `None`. The errors and one
example are in the rustdoc. The items are not re-exported at the crate root.

Precession is the crate's IAU 1976 `precess_equatorial`. Proper motion is not applied. Only one
method is given: no second published method with a significant difference was identified.

## Method, citations and reference values

No external source text was read (`read: none`). The boundary frame (Delporte 1930) and the row
lookup (Roman 1987) are stated from memory. `tests/constellations.rs` uses made-up rows: lookup
decisions follow from their construction, and B1875.0 places are computed in the test with rotation
matrices from the IAU 1976 expressions. The coefficients are the same published ones as in the crate,
so this checks the computation, not the coefficients. No real star is checked against a real boundary.

## Left out

- **Boundary table.** No table is in the repository or in `PROVENANCE.md`, this run had no network,
  and the data terms of the candidate tables (for example the catalogue of Roman 1987) were not
  checked. A later task can add one after the owner clears its source and licence; the lookup takes
  it unchanged if it has the row form above.
- **Python** is built. ctypes is `python/pyrmathsky/_constellations.py` and pyo3 is
  `python/pyo3/src/lib.rs`: `constellation_at` and `constellation_at_b1875`.
  `python/tests/test_constellations.py` uses made-up rows. The scalar fixture replay still skips the
  two names, because there is no fixture file for them. **Wasm** is built in `wasm/`. The Go port
  is built: `go/constellations.go` has `ConstellationAt`, `ConstellationAtB1875`, `ConstellationBoundary`
  and `JdB1875`, tested in `go/constellations_test.go` with the same made-up rows as the Rust test.
- **Ada port:** built. `ada/src/ricemath_sky-constellations.ads` (generic `Ricemath_Sky.Constellations`) has
  `Constellation_At`, `Constellation_At_B1875`, `Boundary`, `Boundary_List`, `Match` and `Jd_B1875`;
  `ada/tests/src/constellation_tests.adb` runs the same made-up rows as the Rust test, in Float and Long_Float.
- **Perl binding:** built. `Math::RiceMath::Sky::constellation_at` and `::constellation_at_b1875` call the C
  functions of `capi/`. Rows are hash references. They are not in `@EXPORT_OK` (the native replay stream has no
  line for them); `perl/t/04-constellation.t` tests them and skips when the C library is missing.
- **Spec and fixtures:** built. `spec/constellations.yaml` and the generated
  `tests/fixtures/constellations.tsv` define both lookup functions with made-up boundary rows.
- **Excel Office.js and XLL:** built. `SKY.CONSTELLATION_AT` and
  `SKY.CONSTELLATION_AT_B1875` take a four-column numeric boundary matrix and return
  `[has_match, packed_label]`. Labels pack three ASCII bytes as `b0*65536+b1*256+b2`.
  `wasm/examples/fixture_results.rs --constellations` checks oracle outcomes and emits
  native result bits; wasm, Office.js and Wine XLL replay all 67 representable rows.
  The two null-pointer fixtures belong to the C tests because Excel takes values.
  C errors retain their exact status in wasm and map to Excel cell errors on both routes.
