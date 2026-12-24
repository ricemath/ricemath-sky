# Ada library: tests

The gate builds the AUnit tests in `ada/tests` in a new folder and runs them from `ada/` (`ada/run_tests.sh`). It needs `gprbuild` and `aunit.gpr` on `GPR_PROJECT_PATH`; the default folders `/usr/share/gpr`, `/usr/local/share/gpr` and `$HOME/.local/share/gpr` are added when they are not there. A missing tool, a build error or a failed test fails the gate step.

Float (f32) event times: the spacing of a Julian day in f32 is 0.125 to 0.25 day, so a Float event time is checked against `2*epsilon*abs(o)` only for rows whose Julian-day input (a1) is exact in f32; the latitude and longitude inputs are rounded to f32 and are not tested for exactness.

Float event times resolve to the f32 spacing at their value (about 0.25 day near Julian day 2.46 million, so the bound 2*epsilon*abs(o) is larger than that step); Long_Float keeps the f64 bounds of every row.

The Float search samples each hour, but these sample times round to steps of 0.25 day. When a rise and a set are closer than one step (a very short night or a very short day), Float can report no event. Use `Long_Float` for these dates.

## Plain call

```ada
R : constant Refr.Result := Refr.Refraction_From_Apparent (0.1, 1010.0, 10.0);
```

## Numbers with an uncertainty

Each input becomes one `Measured` number `(value, std_dev)`, in the same order as the plain call.

```ada
P : constant Refr.Propagated :=
  Refr.Refraction_From_Apparent ((0.1, 0.001), (1010.0, 1.0), (10.0, 0.5));
V : constant Long_Float := Refr.U.Value (P);   --  same bits as the plain call
S : constant Long_Float := P.Std_Dev;
```

Read the note with `Refr.U.Image (P.Note)`: an empty text, `near_limit: <input>` (the result is complete and no exception is raised), or `unavailable: <reason>` (`Value` raises `Binding_Error`). A bad std_dev (negative, infinite or NaN) or an error of the core raises `Binding_Error`; the message names std_dev. Plain calls do not change.

Written so far: `Refraction_From_Apparent` and `Refraction_From_True`. The other in-scope functions of docs/uncertainty-scope.md follow in a continuation task.
