Plan: fix gate failures in capi/tests/sverif_recheck.c (main complexity, multi-decl, memcmp of structs) and go/ lint issues (exhaustive, unparam).
Approach: split main into small functions, compare struct fields instead of memcmp, then run tools/gate.sh.
- 2026-12-07T04:51:44Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-02f26cd9a6dc401ba3e0b0e2fa08f765.md.
- 2026-12-07T04:55:47Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/worker-notes/demand-02f26cd9a6dc401ba3e0b0e2fa08f765.md, go/cgo/sverif_recheck_test.go, go/sverif_recheck_test.go.
- 2026-12-07T04:56:49Z launcher: no commit for 61 s; 395 s elapsed. Files changed so far: docs/worker-notes/demand-02f26cd9a6dc401ba3e0b0e2fa08f765.md, go/cgo/sverif_recheck_test.go, go/sverif_recheck_test.go.
- 2026-12-07T04:58:20Z launcher: no commit for 60 s; 487 s elapsed. Files changed so far: docs/worker-notes/demand-02f26cd9a6dc401ba3e0b0e2fa08f765.md, go/cgo/sverif_recheck_test.go, go/sverif_recheck_test.go, python/tests/test_sverif_recheck.py.
- 2026-12-07T04:59:21Z launcher: no commit for 60 s; 547 s elapsed. Files changed so far: docs/worker-notes/demand-02f26cd9a6dc401ba3e0b0e2fa08f765.md, go/cgo/sverif_recheck_test.go, go/sverif_recheck_test.go, python/tests/test_sverif_recheck.py.
- 2026-12-07T05:00:21Z launcher: no commit for 60 s; 607 s elapsed. Files changed so far: docs/worker-notes/demand-02f26cd9a6dc401ba3e0b0e2fa08f765.md, go/cgo/sverif_recheck_test.go, go/sverif_recheck_test.go, python/tests/test_sverif_recheck.py.
