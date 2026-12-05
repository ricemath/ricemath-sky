Plan: bind the 3 skipped functions (rise_transit_set callback; gregorian_easter and lunar_shadow_radii multi-out pointers).
Generator: parse trailing out pointers and the body/ctx callback pair; MEX table gets a callback flag and a ctx argument.
Callback: ricemath_sky_guard.m wraps the user function in try/catch and keeps the MException in a containers.Map; wrapper rethrows after the MEX call.
Tests: matlab/tests/test_shapes.m with bits from the fixture_results TSV (one Rust run).
Note: header has no slice or buffer argument, so no length rule applies.
