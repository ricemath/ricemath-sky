# Worker notes: demand-8bd2654cc3cc4bd6abed7b65e1946629 (SKY-PYTHON-WHEEL-PYRMSKY fix)

Plan: the reported "failure" line is the normal summary of wasm/tests/f64-fixtures.mjs (counts of expected
error rows), so the fact parser may have picked it from a gate that failed elsewhere. Run tools/gate.sh,
find the real failing step, fix it inside the task scope (python packaging rename ricemath_sky -> pyrmsky).

- run gate.sh to find the real failure.
- 2026-12-07T20:12:05Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-8bd2654cc3cc4bd6abed7b65e1946629.md, tools/gate.sh.
- 2026-12-07T20:13:06Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-8bd2654cc3cc4bd6abed7b65e1946629.md, tools/gate.sh.
- 2026-12-07T20:14:06Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-8bd2654cc3cc4bd6abed7b65e1946629.md, tools/gate.sh.
- 2026-12-07T20:15:07Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-8bd2654cc3cc4bd6abed7b65e1946629.md, tools/gate.sh.
- 2026-12-07T20:16:07Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .gitignore, Cargo.toml, docs/release-checklist-0.1.md, docs/worker-notes/demand-8bd2654cc3cc4bd6abed7b65e1946629.md, tools/gate.sh.
- Full `nice -n 10 tools/gate.sh` on the merged head (fc428589): ends with GATE GREEN.
- `node wasm/tests/check-types.mjs target/wasm/ricemath_sky_wasm.wasm`: exit 0. The "386 errors" in its
  summary are expected error rows that the fixtures contain, not failures. So the failing gate fact was a false
  positive from that summary line, or it came from the head before the dev-002 merge. No source change is needed.
- Last line: no code change. Only these notes are committed.
