# X06: local circumstances of solar eclipses

Task SKY-X06-LOCAL-CIRCUMSTANCES-OF-SOLAR-RS. Rust crate only.

## Result

| Item in the task text | Status | Evidence |
|---|---|---|
| Geocentric solar eclipse (greatest eclipse, kind) | already present | `next_solar_eclipse` in `src/phases.rs` |
| Contact times for an observer | built | `local_solar_eclipse` |
| Magnitude for an observer | built | `local_solar_eclipse` |

A name search of `src/` found no local circumstances before this task.

## New public items (module `ricemath_sky::phases`)

```rust
pub fn local_solar_eclipse(
    jd_tt: f64, delta_t: f64, latitude: f64, longitude: f64, height_m: f64,
) -> Result<Option<LocalSolarEclipse>, Error>;

pub enum LocalSolarEclipseKind { Partial, Annular, Total }

pub struct LocalContact { pub jd_tt: f64, pub sun_altitude: f64 }

pub struct LocalSolarEclipse {
    pub kind: LocalSolarEclipseKind,
    pub maximum: LocalContact,
    pub magnitude: f64,
    pub moon_sun_ratio: f64,
    pub first_contact: LocalContact,
    pub second_contact: Option<LocalContact>,
    pub third_contact: Option<LocalContact>,
    pub fourth_contact: LocalContact,
}
```

The items are not re-exported at the crate root: `src/lib.rs` is not a file of this row.

## Behaviour for ports

- Inputs: `jd_tt` near the eclipse (TT), `delta_t = TT - UT1` in seconds, geodetic latitude and
  east-positive longitude in radians, height in metres.
- `jd_tt` within 365250 days of J2000.0; `|delta_t| <= 1e6`; `height_m` in `[-10000, 100000]`.
- `Ok(None)`: the disks do not overlap for this observer within `jd_tt` +/- 0.25 day.
- The function does not test the horizon. A negative `sun_altitude` means the Sun is below the
  geometric horizon at that instant. No refraction is applied.
- Method: see `formula` in `spec/local_solar_eclipse.yaml`.

## The two magnitude conventions

Tables use one of two values for a total or annular eclipse, and they differ clearly. Both are
fields of the result: `magnitude` (fraction of the Sun diameter covered) and `moon_sun_ratio`
(Moon diameter over Sun diameter). They are fields of one function, so no method abbreviation is in
a function name.

## Reference values

`tests/reference/local_solar_eclipse.tsv` (not in `tests/data/`: the WebAssembly check requires a
binding for every function of that folder, and this function is in the Rust crate only; a later
port row can move it), made by `tools/oracle/gen_local_solar_eclipse.py` (mpmath at
40 digits, and numpy float64). The references evaluate the same Sun and Moon model as the crate;
they check the computation, not the accuracy of the model against observation. No published
eclipse table was read (the run was offline).

## Accuracy

The accuracy of the times against observation is not measured. It is limited by the Sun model
(about 0.01 degree), by the truncated Moon series, and by `delta_t` of the caller. A place near the
edge of the path can get the wrong kind.

## Left out

- A second method (Besselian elements): it describes the same geometry; no significant
  difference of results was shown from a source that was read.
- Obscuration (fraction of the Sun area covered): not named in the task.
- Position angles of the contacts: not named in the task.
- Lunar limb profile: needs a data table; none with a clear licence is in the repository.
- A search for the next eclipse seen at a place: call `next_solar_eclipse`, then this function.
- The MATLAB/Octave form is `ricemath.sky.local_solar_eclipse` (test:
  `matlab/tests/test_local_eclipse.m`). The Excel form is `SKY.LOCAL_SOLAR_ECLIPSE`, a row of 16
  numbers, in Office.js (`excel/tests/local_eclipse.test.ts`) and in the XLL
  (`excel-xll/tests/harness.c`, bit comparison with the C form).
- The Ada form is `Local_Solar_Eclipse` in `ada/src/ricemath_sky-phases.ads` (`Has_Eclipse` False is the Rust
  `Ok(None)`; `Has_Inner` says if the second and third contacts exist; reference values are checked at f64
  width only). The Perl form is `local_solar_eclipse` in `Math::RiceMath::Sky::LocalEclipse` (`undef` is
  `Ok(None)`). Tests: `ada/tests/src/phase_tests.adb` and `perl/t/05-local-eclipse.t`.
- The C form is `rm_sky_local_solar_eclipse` (flat struct `rm_sky_local_eclipse`; an absent part has
  flag 0 and value NaN). The JavaScript/TypeScript form is `Sky.localSolarEclipse` (null or nested
  object; no `F64` entry). Tests: `capi/tests/local_solar_eclipse.rs`, `wasm/src/lib.rs`
  (`local_solar_eclipse_equals_rust`) and `wasm/tests/replay.mjs`.
- The Go form is `NewLocalSolarEclipse` in `go/phases.go`. A nil result is the Rust `Ok(None)`.
- The Python form is `pyrmathsky.local_solar_eclipse` (ctypes and pyo3; a dataclass result, or
  `None` for the Rust `Ok(None)`). Test: `python/tests/test_local_solar_eclipse.py`.
