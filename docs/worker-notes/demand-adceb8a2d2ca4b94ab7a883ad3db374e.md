# SKY-REFACTORY-3-FORMULAS-CHECK-SPECS

Clear ruff v1 findings in `tools/oracle/formulas.py` and `tools/check_specs.py` with behaviour unchanged.

Why: lint standard v1 recorded these sites in `tools/lint/ruff-baseline.toml`. This row fixes the code and drops those pairs. Arithmetic order stays. If `formulas.py` is in `tests/fixtures/MANIFEST`, only its sha256 line changes (owner rule R2); fixtures stay byte-identical.

Next: read the two files, ruff baseline, and MANIFEST, then run ruff and fix each finding.
