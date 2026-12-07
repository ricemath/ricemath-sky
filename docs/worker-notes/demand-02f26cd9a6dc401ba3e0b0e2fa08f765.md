Plan: fix gate failures in capi/tests/sverif_recheck.c (main complexity, multi-decl, memcmp of structs) and go/ lint issues (exhaustive, unparam).
Approach: split main into small functions, compare struct fields instead of memcmp, then run tools/gate.sh.
