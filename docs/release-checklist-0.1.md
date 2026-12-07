# Release 0.1.0 checklist for the owner

Release 0.1.0 is prepared but not published. This dry run keeps `publish = false` and creates no tag.
Only the owner performs the first publish.

1. Review the package contents below, including the fixture (about 0.6 MB), and decide whether to
   include it. Remove `publish = false` from `Cargo.toml` when ready to publish.
2. Run `tools/gate.sh`; require exit 0 and the final line `GATE GREEN`.
3. Run `cargo package --offline --locked --list` from the clean release checkout; review the list again.
4. Run `cargo publish --dry-run` and review its result.
5. Run `cargo publish`.
6. Tag the published release `v0.1.0`.

## Open points from PLAN.md

- Accuracy against a real ephemeris remains unmeasured; there is no independent astronomy-package
  comparison. The solar and lunar accuracy figures are stated model accuracy.
- Python lint baseline exceptions remain in `tools/lint/ruff-baseline.toml` (36 file/code pairs).
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint; a build with the 1.85
  toolchain has not been performed.
- Adding a CI workflow remains an owner step. Speed has not been measured.

The seed's unmet function-bound item is resolved by the implemented functions and the gate's fixture
replays and validation report. Historical seed notes remain in PLAN.md.

## Package contents

Command: `cargo package --offline --locked --list --allow-dirty`.
The list below records its stdout for this dry run; Cargo normalizes `Cargo.toml` and includes
`Cargo.toml.orig` in the package.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-5e9bbe0c295f4a5c8eb2ed562b3384ec.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/frames.yaml`
- `spec/illumination.yaml`
- `spec/moon.yaml`
- `spec/moon_events.yaml`
- `spec/parallax.yaml`
- `spec/phases.yaml`
- `spec/refraction.yaml`
- `spec/riseset.yaml`
- `spec/sun.yaml`
- `spec/sun_events.yaml`
- `spec/time.yaml`
- `src/constants.rs`
- `src/error.rs`
- `src/frames.rs`
- `src/illumination.rs`
- `src/lib.rs`
- `src/math.rs`
- `src/moon.rs`
- `src/moon_events.rs`
- `src/parallax.rs`
- `src/phases.rs`
- `src/refraction.rs`
- `src/riseset.rs`
- `src/sun.rs`
- `src/sun_events.rs`
- `src/time.rs`
- `tests/common/mod.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures.rs`
- `tests/frames.rs`
- `tests/illumination.rs`
- `tests/moon.rs`
- `tests/moon_events.rs`
- `tests/parallax.rs`
- `tests/phases.rs`
- `tests/refraction.rs`
- `tests/replay_guard.rs`
- `tests/riseset.rs`
- `tests/sun.rs`
- `tests/sun_events.rs`
- `tests/time.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`

Both `tests/fixtures/` and `tools/` are included, as listed above.
The owner decides whether to retain the approximately 0.6 MB fixture in the published package.
