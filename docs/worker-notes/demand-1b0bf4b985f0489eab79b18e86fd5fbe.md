Plan: fix MSRV-incompatible code at capi/src/uncertain_u.rs:24,39 (1.85 compat), add rustup 1.85.0 cargo check step to tools/gate.sh before tests, run focused checks.
Fixed: run_u _ const arg -> count block in capi/src/uncertain_u.rs; checking 1.85
Added MSRV gate step before cargo test; generator template patched too. Next: test the step snippet, bash -n, focused checks.
- 2026-12-27T01:09:54Z launcher: no commit for 62 s; 130 s elapsed. Files changed so far: capi/src/uncertain_u.rs, docs/worker-notes/demand-1b0bf4b985f0489eab79b18e86fd5fbe.md, tools/gate.sh, tools/gen_capi_measured.py.
Last: capi fmt ok, capi tests ok, MSRV check passes 1.85.0. Committing; CHANGELOG not changed (optional).
