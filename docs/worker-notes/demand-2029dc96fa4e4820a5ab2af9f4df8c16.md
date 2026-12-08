# Worker notes: SKY-REFACTORY-10-PHASES-TEST-REPLAY-TEST-RISESET
Plan: check whether the 10 listed files (go/*, python tests) hold any lint standard v1 baseline entry or finding.
If baselines already hold none and the gate is green, make no source change (hint says close as already satisfied).
Otherwise fix each finding and lower tools/lint/baseline.txt and ruff-baseline.toml.
- ruff (python/ruff.toml, gate config) reported I001 in test_example/test_package/test_positions_and_events; fixed with ruff --fix (import order only). Baselines hold no entry for these files.
