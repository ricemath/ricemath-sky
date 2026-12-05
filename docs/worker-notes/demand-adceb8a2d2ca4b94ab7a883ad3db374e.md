# SKY-REFACTORY-3-FORMULAS-CHECK-SPECS

Clear ruff v1 findings in `tools/oracle/formulas.py` and `tools/check_specs.py` with behaviour unchanged.

Why: lint standard v1 recorded these sites in `tools/lint/ruff-baseline.toml`. This row fixes the code and drops those pairs. Arithmetic order stays. If `formulas.py` is in `tests/fixtures/MANIFEST`, only its sha256 line changes (owner rule R2); fixtures stay byte-identical.

Next: read the two files, ruff baseline, and MANIFEST, then run ruff and fix each finding.
- 2026-12-05T00:02:17Z launcher: no commit for 60 s; 94 s elapsed. Files changed so far: docs/worker-notes/demand-adceb8a2d2ca4b94ab7a883ad3db374e.md.
- 2026-12-05T00:03:18Z launcher: no commit for 60 s; 155 s elapsed. Files changed so far: docs/worker-notes/demand-adceb8a2d2ca4b94ab7a883ad3db374e.md.
- 2026-12-05T00:04:18Z launcher: no commit for 60 s; 216 s elapsed. Files changed so far: docs/worker-notes/demand-adceb8a2d2ca4b94ab7a883ad3db374e.md.
- 2026-12-05T00:05:19Z launcher: no commit for 60 s; 276 s elapsed. Files changed so far: docs/worker-notes/demand-adceb8a2d2ca4b94ab7a883ad3db374e.md.
- 2026-12-05T00:06:19Z launcher: no commit for 60 s; 336 s elapsed. Files changed so far: docs/worker-notes/demand-adceb8a2d2ca4b94ab7a883ad3db374e.md.
- 2026-12-05T00:07:20Z launcher: no commit for 60 s; 397 s elapsed. Files changed so far: docs/worker-notes/demand-adceb8a2d2ca4b94ab7a883ad3db374e.md.
- 2026-12-05T00:08:20Z launcher: no commit for 60 s; 458 s elapsed. Files changed so far: docs/worker-notes/demand-adceb8a2d2ca4b94ab7a883ad3db374e.md.
