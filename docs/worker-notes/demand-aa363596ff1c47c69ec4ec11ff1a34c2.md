# Worker notes demand-aa363596

Plan: fix post-check findings in python/tests/test_sverif_recheck.py (ruff I001, pyright None operands,
refurb FURB102/FURB123, bloat budget 686 > 400 lines) by cutting the file and reusing test_replay.py helpers.
Then run tools/gate.sh to confirm GATE GREEN (C lint, Go lint, rust gate test from earlier reviews).

- start: read the python test and test_replay.py helpers.
- bloat 686 = sum of the 4 recheck test files; cut to 398 lines: cgo reuses evaluate/distance, Go reuses num/diff/must, C merged to 4 functions, Python dropped pytest (I001), fixed None operand, FURB102/123.
- direct `go test` needs approval; running tools/gate.sh in background to verify.
- gate run 1: C lint and gate Python lint green; strict ruff in refactory_formulas_check_specs failed (E501, EM102, PLR2004, PLC0207). Fixed; rerunning gate.
- gate run 2: exit 0, last line GATE GREEN. Recheck files total 395 lines. Done.
- 2026-12-07T05:25:32Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: README.md, capi/tests/sverif_recheck.c, docs/sverif/report.md, docs/worker-notes/commit-msg-aa3635.txt, docs/worker-notes/demand-aa363596ff1c47c69ec4ec11ff1a34c2.md, go/cgo/sverif_recheck_test.go, go/sverif_recheck_test.go, python/tests/test_sverif_recheck.py, tests/sverif.rs, tools/gate.sh.
