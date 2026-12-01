# tools/oracle

Python tools that make the fixtures. They need mpmath and numpy (system Python is enough; no virtual
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (the stated model of each function in mpmath at 40 digits), route S (an independent mpmath calculation: Python calendar ordinals, rotation matrices, the Kepler equation for the Sun, a second lunar series, vector differences, a secant solve for each event) and route X (numpy float64 of the textbook forms). |
| `gen_fixtures.py` | The grids, the input error rows and the tolerances. Writes `values.tsv` and `MANIFEST`. It stops when routes O and S differ by more than the bound of the function, when the float64 mirror of the solar method misses a quarter of the tolerance, or when a row cannot be computed. |

Run from the repository root (about 1 to 1.5 minutes):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until
the generator is run again. Function rows do not run it and do not edit this directory.

Use `--density K` (a positive integer, default 1) to retain the original samples and insert intermediate inputs in each fixture family, with unchanged tolerance rules.
For K greater than 1, `--out DIR` is required and must be outside `tests/fixtures/`, for example `nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --density 10 --out target/dense-fixtures`; the dense header states the density.
