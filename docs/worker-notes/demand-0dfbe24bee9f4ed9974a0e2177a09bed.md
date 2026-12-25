Plan: inspect r/ and python uncertain impl, add R uncertain support + tests + docs. Thu Dec 24 11:54:56 PM UTC 2026
Thu Dec 24 11:55:16 PM UTC 2026 read python impl; plan: add rm_propagate to r C glue + R wrappers in functions.R + tests/docs. building capi first
Thu Dec 24 11:56:55 PM UTC 2026 wrote C propagate glue + R .rm_run_uncertain + r/tests/testthat/test-uncertain.R; running run.sh
Thu Dec 24 11:57:18 PM UTC 2026 R tests pass; next: feature files, pytest wrappers, docs (python/README, docs/python.md, r/README), CHANGELOG, gate
- 2026-12-25T00:00:22Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: CHANGELOG.md, docs/python.md, docs/worker-notes/demand-0dfbe24bee9f4ed9974a0e2177a09bed.md, python/README.md, r/R/functions.R, r/README.md, r/src/ricemath_sky_r.c, r/tests/testthat/test-uncertain.R, tests/features/r_uncertain_scalars.feature, tests/features/uncertainty_user_examples.feature, tests/test_bdd_python_uncertain_scalars.py, tests/test_bdd_r_uncertain_scalars.py.
Fri Dec 25 12:01:05 AM UTC 2026 committed; gate running in background (lint fixed)
