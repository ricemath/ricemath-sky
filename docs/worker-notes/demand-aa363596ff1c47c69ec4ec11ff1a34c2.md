# Worker notes: SKY-SVERIF-FIX-R2-2-BINDINGS rev 4

Plan: run tools/gate.sh to see current failures (clang-tidy on capi/tests/sverif_recheck.c,
golangci-lint exhaustive/unparam in go tests, refactory_formulas_check_specs ruff cache test).
Fix each finding inside the allowed paths only, then re-run the gate to GATE GREEN.
- Gate run 1: clang-tidy and golangci findings already fixed at head; only failure was ruff on
  python/tests/test_sverif_recheck.py (INP001, I001). Fixed like peer tests: shebang, mode 755, import group.
