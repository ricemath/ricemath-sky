# Ada library: tests

The gate builds the AUnit tests in `ada/tests` in a new folder and runs them from `ada/` (`ada/run_tests.sh`). It needs `gprbuild` and `aunit.gpr` on `GPR_PROJECT_PATH`; the default folders `/usr/share/gpr`, `/usr/local/share/gpr` and `$HOME/.local/share/gpr` are added when they are not there. A missing tool, a build error or a failed test fails the gate step.

Float (f32) event times: the spacing of a Julian day in f32 is 0.125 to 0.25 day, so a Float event time is checked against `2*epsilon*abs(o)` only for rows whose Julian-day input (a1) is exact in f32; the latitude and longitude inputs are rounded to f32 and are not tested for exactness.

Float event times resolve to the f32 spacing at their value (about 0.25 day near Julian day 2.46 million, so the bound 2*epsilon*abs(o) is larger than that step); Long_Float keeps the f64 bounds of every row.

The Float search samples each hour, but these sample times round to steps of 0.25 day. When a rise and a set are closer than one step (a very short night or a very short day), Float can report no event. Use `Long_Float` for these dates.
