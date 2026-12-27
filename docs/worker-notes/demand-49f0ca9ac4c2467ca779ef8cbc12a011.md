Plan: switch r/src/Makevars to static lib; add testthat test that runs README examples; keep gate green (partial run).
- wrote Makevars (static lib) and r/tests/testthat/test-readme.R; next: run r/tests/run.sh with built .a
- R install ok with .so removed; README test passes. next: git diff check, CHANGELOG, commit
- verified: static link install works without .so; test passes. Finishing: commit notes.
