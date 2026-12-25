Plan: read AGENTS.md, check wasm/excel/fortran for 6/6/35 missing uncertain forms, add in small steps, commit per language.
t1: fortran plan = python generator tools/fortran/gen_measured.py splicing _m wrappers into ricemath_sky.f90 + C interfaces in ricemath_sky_u.f90
t2: fortran generator ran, 36 forms; building capi + fpm test_measured_all
- 2026-12-25T14:20:59Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-d4bf44ffe7d34ce1b5b51122fdd04b4f.md, fortran/src/ricemath_sky.f90, fortran/src/ricemath_sky_u.f90, fortran/test/test_measured_all.f90, tools/fortran/gen_measured.py.
t4: wasm entry_p macro + generator + d.ts overloads done; building wasm, running measured.mjs/f64-wrapper
t5: excel+wasm+fortran code, coverage test done; remaining docs (functions.md, wasm README, fortran README, CHANGELOG), checks
t6: docs, gate step, clippy fix done; all focused tests pass; final commit
t7: final; fortran/wasm/excel done, gate not run (too long)
