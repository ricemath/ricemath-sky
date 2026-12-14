Plan: fix listed Go/Python lint sites by reading code, update baselines. Behaviour unchanged.
Done: Go named results/range ptr/misspell/regexp; ruff I001 fixed. Left: callbacks.go dupImport/errcheck, phases_test boolExprSimplify (false positive). cgo test needs release lib.
