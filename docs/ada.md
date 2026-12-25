# Ada library: tests

The gate builds the AUnit tests in `ada/tests` in a new folder and runs them from `ada/` (`ada/run_tests.sh`). It needs `gprbuild` and `aunit.gpr` on `GPR_PROJECT_PATH`; the default folders `/usr/share/gpr`, `/usr/local/share/gpr` and `$HOME/.local/share/gpr` are added when they are not there. A missing tool, a build error or a failed test fails the gate step.

Float (f32) event times: the spacing of a Julian day in f32 is 0.125 to 0.25 day, so a Float event time is checked against `2*epsilon*abs(o)` only for rows whose Julian-day input (a1) is exact in f32; the latitude and longitude inputs are rounded to f32 and are not tested for exactness.

Float event times resolve to the f32 spacing at their value (about 0.25 day near Julian day 2.46 million, so the bound 2*epsilon*abs(o) is larger than that step); Long_Float keeps the f64 bounds of every row.

The Float search samples each hour, but these sample times round to steps of 0.25 day. When a rise and a set are closer than one step (a very short night or a very short day), Float can report no event. Use `Long_Float` for these dates.

## Use from source

The package is not on the Alire index yet. Use the library from a clone of the repository:

1. Add `with "/path/to/ricemath-sky/ada/ricemath_sky.gpr";` to your own project file.
2. Build with `gprbuild -P your_project.gpr`.

When the package is on the Alire index, `alr with ricemath_sky` adds it.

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

Written so far: the refraction pair, the six `Time` functions, the `Frames` functions (all in the C header's first group), `Sun.Sun_Position` (a record of five `Propagated` outputs), `Illumination` (`Phase_Angle`, `Illuminated_Fraction`, `Bright_Limb_Angle`) and `Galactic_To_Equatorial`. `Bright_Limb_Angle` raises `Binding_Error` (unavailable) when the Sun and the Moon are in the same or the opposite direction and an input has std_dev > 0. Part 1 of the rest: `Sun.Equation_Of_Time`, `Sun.Sun_Hour_Angle`, `Sun.Sun_Horizontal`, `Moon.Moon_Position` (a record of seven `Propagated` outputs), `Moon.Moon_Topocentric`, `Moon.Moon_Horizontal`, `Parallax.Geocentric_Observer`, `Parallax.Topocentric_Equatorial` and `Phases.Moon_Illumination` (three outputs). The value has the bits of the plain call. These functions have no closed gradient in Ada: the gradient is a central difference with one Richardson step of the plain call (`Uncertain.Num_Propagate`), with the whole-turn jump of an angle removed. The std_dev uses the full gradient and the correlation matrix. The horizontal functions raise `Binding_Error` (unavailable) at the zenith when an input has std_dev > 0.

Done in part 2: `Phases.Lunar_Shadow_Radii`, `Next_Moon_Apsis`, `Next_Moon_Node`, `Next_Lunar_Eclipse`, `Next_Solar_Eclipse` (the start day only selects the event, so the slope is 0; unavailable when the event changes within 2 standard deviations of it), and `Planet_Events.Next_Apsis_Kepler` with a `Measured` for the time and for each orbit element (`Orbit_Measured`); the time has the note Unavailable where it jumps by one period within 2 standard deviations of the apsis (the seam of the Rust core).

The user page `docs/pages/ada-uncertainty.md` lists every function with a `Measured` overload, each with a plain call and a call with an uncertainty. `tools/gen_ada_uncertainty_docs.py` writes it; do not edit it by hand.
