Plan: fix MSRV-incompatible code at capi/src/uncertain_u.rs:24,39 (1.85 compat), add rustup 1.85.0 cargo check step to tools/gate.sh before tests, run focused checks.
Fixed: run_u _ const arg -> count block in capi/src/uncertain_u.rs; checking 1.85
Added MSRV gate step before cargo test; generator template patched too. Next: test the step snippet, bash -n, focused checks.
