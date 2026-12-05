Plan: bind the 3 skipped functions (rise_transit_set callback; gregorian_easter and lunar_shadow_radii multi-out pointers).
Generator: parse trailing out pointers and the body/ctx callback pair; MEX table gets a callback flag and a ctx argument.
Callback: ricemath_sky_guard.m wraps the user function in try/catch and keeps the MException in a containers.Map; wrapper rethrows after the MEX call.
Tests: matlab/tests/test_shapes.m with bits from the fixture_results TSV (one Rust run).
Note: header has no slice or buffer argument, so no length rule applies.
- 2026-12-05T00:51:42Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/worker-notes/demand-ab610b9bcb204dcda20f04e3de392dbd.md, matlab/generated/+ricemath/+sky/gregorian_easter.m, matlab/generated/+ricemath/+sky/lunar_shadow_radii.m, matlab/generated/+ricemath/+sky/rise_transit_set.m, matlab/generated/ricemath_sky_mex_table.h, matlab/src/mex_core.c, matlab/src/ricemath_sky_call.m, matlab/src/ricemath_sky_guard.m, matlab/tests/test_shapes.m, tools/matlab/gen_mex.py.
