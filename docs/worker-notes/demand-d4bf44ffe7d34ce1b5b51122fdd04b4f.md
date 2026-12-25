Plan: read AGENTS.md, check wasm/excel/fortran for 6/6/35 missing uncertain forms, add in small steps, commit per language.
t1: fortran plan = python generator tools/fortran/gen_measured.py splicing _m wrappers into ricemath_sky.f90 + C interfaces in ricemath_sky_u.f90
t2: fortran generator ran, 36 forms; building capi + fpm test_measured_all
