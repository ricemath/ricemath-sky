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

