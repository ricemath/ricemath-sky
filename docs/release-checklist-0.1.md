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

## crates.io package

`Cargo.toml` has an `include` list (`src/`, `tests/`, `examples/` and the release files). The gate
step `crates.io package: file list and size` checks the list and the archive size. Output line on
this repository:

    crates.io package: 75 files, archive 381876 bytes

Extra paths of the `include` list: none (`EXTRA = ()` in the gate step). The tests of the crate's
functions read only files under `tests/` (`tests/data/`, `tests/fixtures/`, `tests/sverif/generated/`).

Left out of the package (owner answer 2026-12-07: the package holds the crate and the tests of its
functions, not the tests of the repository). Each is a `"!/tests/<file>.rs"` entry at the end of
`include`; the test files stay in the repository and the gate runs them:

- `tests/doc_examples.rs`: reads `docs/guide/`.
- `tests/sverif.rs`: reads `spec/`, `docs/sverif/report.md`, `tools/oracle/`, `tools/sverif/`.
- `tests/refactory_formulas_check_specs.rs`: reads `tools/gate.sh`, `tools/check_specs.py`,
  `tools/lint/`, `tools/oracle/formulas.py`.
- `tests/refactory_lints_fixtures.rs`: reads `tools/check_fixtures.py`, `tools/lint/`.
- `tests/refactory_validation_report.rs`: `include_str!` of `tools/lint/baseline.txt` (no build).
- `tests/check_fn_docs.rs`, `tests/lint_standard.rs`: run scripts under `tools/lint/`.
- `tests/oracle_density.rs`: runs `tools/oracle/gen_fixtures.py`.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-sky`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-sky-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: add the environment `crates-io` with required
   reviewers.
3. Later versions: set `version` in `Cargo.toml`, merge, then push the tag `v<version>`. The
   workflow `.github/workflows/release.yml` runs the gate, checks the tag against the version, and
   publishes only a version that is not on crates.io.

Proof (step 7), `cargo package --allow-dirty --offline` and `cargo test --offline` in a copy of
`package/ricemath-sky-0.1.0/` outside the repository: not run in this change (the session could not
run cargo outside the gate). Expected result with the list above: the tests named in the open point
fail; the owner answer sets the extra paths, then the proof runs again.
