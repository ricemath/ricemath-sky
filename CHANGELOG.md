# Release notes

This file lists what is new for a user of each release.

## Unreleased

- Gate: a review (`SKYBUILD_REVIEW_BASE` set to the base commit) runs only the gate steps of the languages that the change touches, through `tools/gate_scope.py`; if a step of that shorter gate fails, the whole gate runs. The merge gate does not set the variable and runs every step. `tests/gate_scope_self_test.rs` runs the script's self-test.
- Docs: the function table of `vb/README.md` gives a description for each of its 29 functions that had none (`ConstellationAt` to `GalacticToEquatorial`), and the three rows that named no package function (`ErrorKind`, `ErrorKindName`, `Version`) now name the C library functions `rm_sky_error_kind`, `rm_sky_error_kind_name` and `rm_sky_version`. The gate runs `tools/check_table_cells.py`, which fails a function-table row with a name and only empty cells.
- Pages: new pages `kotlin/README.md`, `php/README.md`, `swift/README.md` and `vb/README.md` (the packages are in preparation, each page names the page to use now). The Languages line links to them, and `docs/pages/under-construction.md` has no section for these languages.
- C: the shared library names itself (`libricemath_sky_capi.so` on Linux, `@rpath/libricemath_sky_capi.dylib` on macOS), so a program linked with it starts on another machine; it no longer looks for the build folder. `capi/tests/soname.rs` checks the Linux name.
- Perl: `perl/LICENSE` has the full text of the Apache License, Version 2.0 as well as the MIT License, so the distribution carries both licence texts; `perl/t/21-dist.t` checks both.
- Release: each wheel build step of `wheels.yml` runs `tools/python/stage_licences.sh` before `maturin build`, and each wheel job runs `tools/python/check_wheel_licences.py` on its output before the upload, so a wheel with no `LICENSE-MIT`, `LICENSE-APACHE` or `NOTICE` in its `dist-info/licenses/` folder is not published. `tests/release_wheel_licences.rs` checks the workflow text.
- Release: the Python source package is built by `tools/python/build_sdist.sh OUT_FOLDER`, in the gate and in the `wheels.yml` source package job. It moves `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` out of `python/` for the build (maturin takes them from the root crate) and puts them back on exit, also after a failure. `tests/build_sdist_licences.rs` checks the script and that no workflow runs `maturin sdist` directly.
- Rust: `ricemath_sky::whole_task::sun_times` gives sunrise, solar noon, sunset, civil, nautical and astronomical dawn and dusk, the day length, the kind of day (normal, polar day, polar night) and the delta T used, in one record of local clock hours, from a date, a UTC offset, and a latitude and longitude in degrees. `sun_times_u` takes a measured latitude and longitude; its day length uses the gradients of sunrise and sunset together. Not at the crate root; the other languages do not have it yet.
- Tests: the gate and the platform run (`release-ci.yml`) test the crate package as a user gets it: the package is unpacked in a new folder and `cargo test` runs there with no python3, node or git. Tests that read files outside the package or start other programs are not in the package (`include` in `Cargo.toml`); they still run in `tools/gate.sh`. New file `tests/constellations_sources.rs` holds the one repository test that was in `tests/constellations.rs`.
- Gate: the Ada coding rules check (gnatcheck) runs when the tool is installed (the gate adds `$HOME/.local/opt/gnatcheck/gate-bin` to PATH) and fails on any finding. `ada/gnatcheck.rules` uses `+RMetrics_Cyclomatic_Complexity:20`; `Uncertain.Build` is split into private helpers with no change of result.
- Rust API change (for release 0.2.0; the package version does not change yet): the types `Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` of `ricemath_sky::uncertain` are now the shared types of `ricemath-core` (alias `num_core`, a checked copy in `vendor/generated/num-core/`), so a measured value goes into any ricemath library with no conversion. They stay at the same public paths; `Fraction` is exported too, for `Measured::from_fraction`. `Measured::new` now gives the shared `num_core::measured::UncertainError`; `From` turns it into the `UncertainError` of this library with the same input names and texts. The fields of `Measured` are read with `value()` and `std_dev()`. No result, warning or error text changes.
- CI: every platform job of `release-ci.yml` (native, musl, emulated) runs all tests of the C package (`cargo test -p ricemath-sky-capi`, with `cross` for the emulated targets), so `sun_times` and the other C tests now run on each platform. The native job builds the C library first. The pinned template `docs/sources/ci-template/release-ci.yml` follows the workflow. `capi/tests/release_ci_package.rs` fails when a C test file is in neither a job nor the list of exceptions.
- CI: the GitHub gate runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests, not for each `task/...` branch push; a newer push cancels an older gate run of the same ref except for tags and release branches. The check uses corrected tool versions in the updated shared gate image.
- JavaScript, Excel and Fortran: the forms with an uncertainty that were missing. JavaScript and Excel (`_U`) have `next_moon_quarter`, `next_moon_apsis`, `next_moon_node`, `next_lunar_eclipse`, `next_solar_eclipse` and `next_apsis_kepler`. Fortran has 36 forms (`sky_<name>_m`, made by `tools/fortran/gen_measured.py`). A coverage test (`tests/uncertainty_coverage_js_excel_fortran.rs`) in the gate fails when a form is missing. The plain calls do not change.
- Tests: the last tests that start `bash`, `sha256sum`, `cc` or `g++` now skip with a SKIP line when the program is missing; with `RICEMATH_REPO_TESTS=1` a missing program still fails.
- C#: numbers with an uncertainty: `Measured` (value, `StdDev`) and an overload of the same name for each in-scope method, a `MeasuredResult` with `Value`, `StdDev`, `Gradient`, `IsAvailable` and `Warnings`, and a method with the ending `Propagate` that takes spans and a correlation matrix. `SkyErrorKind` gains `BadCorrelation` and `Unavailable`. Plain calls do not change. Added to `csharp/README.md` and the guide page.
- New guide page `docs/guide/numbers-with-an-uncertainty.md`: when to use numbers with an uncertainty, the plain and the uncertain call side by side in each language, warnings, corners, unavailable outputs and correlated inputs. README.md and `docs/pages/functions.md` link to it. Plain calls do not change.
- Excel XLL: 17 more worksheet functions (`SKY.DAY_OF_WEEK`, `DAY_OF_YEAR`, `GREGORIAN_EASTER`, `JD_FROM_UNIX`, `UNIX_FROM_JD`, `EQUINOX_SOLSTICE`, `EQUATION_OF_TIME`, `SUN_HOUR_ANGLE`, `SUN_HORIZONTAL`, `MOON_HORIZONTAL`, `MOON_TOPOCENTRIC`, `LUNAR_SHADOW_RADII`, `NEXT_SOLAR_LONGITUDE`, `NEXT_MOON_APSIS`, `NEXT_MOON_NODE`, `NEXT_LUNAR_ECLIPSE`, `NEXT_SOLAR_ECLIPSE`); `rise_transit_set`, `next_apsis_search` and `planet_transit_search` stay out because they need a function as input.
- R: `local_solar_eclipse`, `next_apsis_kepler`, `constellation_at`, `constellation_at_b1875`, `rise_transit_set`, `next_apsis_search` and `planet_transit_search` (an R error in a callback becomes a `ricemath_sky_error`). Excel add-in and XLL cannot offer the three callback functions: a cell cannot hold a function.
- Go: every function with a `_u` or `_propagate` form in the C header now has a native `U` and `Propagate` form in `go/` (no cgo). A coverage test (`tests/go_uncertainty_coverage.rs`) in the gate fails when one is missing; the page `docs/pages/go-uncertainty.md` (made by `tools/gen_go_uncertainty_docs.py`) shows a plain call and a call with an uncertainty for each. The plain calls do not change.
- Ada: a coverage test (`tests/ada_uncertainty_coverage.rs`) in the gate fails when a function with a `_u` or `_propagate` form in the C header has no `Measured` overload in `ada/src/` (the reasoned list of exceptions is empty). The user page `docs/pages/ada-uncertainty.md` shows a plain call and a call with an uncertainty for each function; `tools/gen_ada_uncertainty_docs.py` makes it.
- Ada: `Measured` overloads (part 1 of the rest) for `Equation_Of_Time`, `Sun_Hour_Angle`, `Sun_Horizontal`, `Moon_Position`, `Moon_Topocentric`, `Moon_Horizontal`, `Geocentric_Observer`, `Topocentric_Equatorial` and `Moon_Illumination`. The gradient is a central difference of the plain call (`Uncertain.Num_Propagate`). The plain calls do not change. `Lunar_Shadow_Radii` and the `next_*` functions follow in a later task.
- Ada: `Measured` overload (part 2) for `Next_Apsis_Kepler`, with the seam of the Rust core. The plain call does not change. `Lunar_Shadow_Radii`, `Next_Moon_Apsis`, `Next_Moon_Node`, `Next_Lunar_Eclipse` and `Next_Solar_Eclipse` have no plain Ada form yet and follow in a later task.
- Ada: numbers with an uncertainty: `Measured` overloads of the same name for `Galactic_To_Equatorial`, `Phase_Angle`, `Illuminated_Fraction`, `Bright_Limb_Angle` and `Sun_Position` (five outputs, each with its own std_dev and gradient), with the Frames, Time and refraction overloads already there. The value has the bits of the plain call. The plain calls do not change. The functions of the second half of the C header follow in a later task.
- Fortran and COBOL: `constellation_at`, `constellation_at_b1875` and `local_solar_eclipse` (Fortran: `sky_constellation_at`, `sky_constellation_at_b1875`, `sky_local_solar_eclipse`; COBOL: `CALL` of the `rm_sky_` names with the new records in `rmsky-types.cpy`). Fortran has a user page, `fortran/README.md`.
- Excel add-in and XLL: a function with `_U` at the end beside each function in scope (`SKY.DELTA_T_U` beside `SKY.DELTA_T`). The arguments are the inputs, then one standard deviation for each real input; the result is one row for each output: value, std_dev, note. Existing formulas do not change.
- Python: a source package that needs no built C library (job `sdist` of `wheels.yml`) and wheels for free-threaded Python 3.14t (job `freethreaded`); both are artifacts named `extra-...` and are not published, and the compiled module stub names every extension function with an AST parity check that needs no mypy.
- COBOL: numbers with an uncertainty: a program with the ending `-U` for each of the 42 functions that have a `_propagate` call (`cobol/src/rmsky-u.cob`, `cobol/copy/rmsky-uncertain.cpy`), a note text for each output (`near_limit: <input>` or `unavailable: <reason>`), and the example `cobol/examples/uncertain.cob`. The plain calls do not change. Ada and Fortran have the first group only; the rest follows in a later row.
- R: the scalar functions accept values of S3 class `uncertain` in any real argument, mixed with plain numbers (accessors `nominal()`, `std_dev()`, optional `covariance()`). Unavailable fields are `NA` with an `unavailable` mapping; `near_limit` warnings name the input. Python and R pages have an Uncertainty section. The plain calls do not change.
- C library: archives for Windows on ARM64 (`aarch64-pc-windows-msvc`) and for the processor levels `x86-64-v3` and `x86-64-v4` (Linux and Windows x86_64); the normal archives stay baseline.
- Java: the shared types for numbers with an uncertainty: `Measured` (with `Measured.exact`), `MeasuredResult` (value, std_dev, gradient, near_limit warnings, unavailable outputs with reasons), the error kinds `BAD_CORRELATION` and `UNAVAILABLE` of `SkyException`, and the helper `Propagate` over the C `_propagate` calls. Every in-scope method with a C `_propagate` form now has an overload of the same name with `Measured` arguments that returns a `MeasuredResult`; its value has the same bits as the plain result. The plain calls do not change.
- Fortran: numbers with an uncertainty (first group) for `sky_julian_day`, `sky_delta_t`, `sky_sun_position`, `sky_moon_illumination`, `sky_illuminated_fraction` and `sky_angular_separation`: the same generic name accepts `measured(value, std_dev)` inputs and an optional correlation matrix. The plain calls do not change.

- C library: the optional header `ricemath_sky_uncertain.h` (it includes the unchanged plain header) with the guarded types `rm_measured`, `rm_measured_out` and the f32 forms, `rm_sky_note_text`, and the `_propagate` and `_propagate_f32` calls for `julian_day`, `delta_t`, `sun_position`, `moon_illumination`, `illuminated_fraction` and `angular_separation`. The other in-scope functions follow in a later row. New error kinds: 7 bad_correlation, 8 unavailable.
- Rust: numbers with an uncertainty for `moon_rise_set`, `sun_rise_set`, `twilight`, `next_solar_longitude`, `moon_illumination`, `next_moon_quarter` and `lunar_shadow_radii`: `name_u` and `name_propagate`. The plain calls do not change.
- Rust: numbers with an uncertainty for `sun_position`, `equation_of_time`, `sun_hour_angle` and `sun_horizontal`: `name_u` and `name_propagate`. The plain calls do not change.

- Rust: numbers with an uncertainty for the functions of `frames` and `illumination`: `name_u` and `name_propagate`. The plain calls do not change.
- C library: a static and a shared library with a header file, for all 27 functions. Build it from a checkout of the repository.
- Go, Perl, MATLAB and Octave, and Excel: you can use the library from these languages. Build each one from a checkout of the repository. They are in no package registry.
- C# and .NET: the NuGet package `RiceMath.Sky` holds the C library for five platforms. The workflow `nuget.yml` builds and tests the package and uploads it as the artifact `nuget-package`; it publishes nothing. `csharp/pack.sh` packs for five platforms and replays the fixtures from the package.
- Ada: the gate builds and runs the AUnit tests (`ada/run_tests.sh`) and fails when a test fails or a tool is missing. The Float sun-event and season replays now use the f32 rule of `docs/ada.md`.

## Rust crate `ricemath-sky` 0.1.2 and Python package `pyrmathsky` 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

## JavaScript and TypeScript package `@ricemath/sky` 0.1.1 (2026-12-11)

- First release on npm.
- A WebAssembly module with a JavaScript wrapper. It gives the functions of the Rust crate.

## Python package `pyrmathsky` 0.1.1 (2026-12-11)

- First release on PyPI.
- The functions of the Rust crate, for Python.

## Rust crate `ricemath-sky` 0.1.1 (2026-12-08)

- The same 27 functions as 0.1.0.

## Rust crate `ricemath-sky` 0.1.0 (2026-12-08)

- First release on crates.io.
- Time: `julian_day`, `calendar_date`, `delta_t`, `tt_from_ut1`, `ut1_from_tt`.
- Frames: `mean_obliquity`, `nutation`, `ecliptic_to_equatorial`, `equatorial_to_horizontal`,
  `greenwich_mean_sidereal_time`, `greenwich_apparent_sidereal_time`, `angular_separation`.
- Positions: `sun_position`, `moon_position`.
- Observer and atmosphere: `geocentric_observer`, `topocentric_equatorial`,
  `refraction_from_apparent`, `refraction_from_true`.
- Events: `rise_transit_set`, `sun_rise_set`, `twilight`, `moon_rise_set`.
- Illumination and phases: `phase_angle`, `illuminated_fraction`, `bright_limb_angle`,
  `moon_illumination`, `next_moon_quarter`.
- All 27 functions are at the crate root. The crate uses `f64`, is `no_std`, allocates nothing and has no unsafe code. Its only dependency is `libm`.
- Accuracy: the Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. The library does not read an ephemeris file.
