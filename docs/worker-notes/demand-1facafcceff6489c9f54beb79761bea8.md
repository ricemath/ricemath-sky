# Worker notes demand-1facafcceff6489c9f54beb79761bea8
- Plan: make the gate run the Ada AUnit tests (default gpr folders on GPR_PROJECT_PATH, fail when gprbuild/AUnit missing), make the test runner exit non-zero on failure, relax Float (f32) event-time checks per phase_tests.adb rule.
- Then run ada/run_tests.sh and fix real faults; update docs/ada.md, CHANGELOG.md.
