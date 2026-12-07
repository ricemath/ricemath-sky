# Changelog

## Unreleased

- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_sky.h`, all 27 functions, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/sky`, private, not published); every fixture row replays under Node with the bits of the native build.

## 0.1.0 (not yet published)

- Time: `julian_day`, `calendar_date`, `delta_t`, `tt_from_ut1`, `ut1_from_tt`.
- Frames: `mean_obliquity`, `nutation`, `ecliptic_to_equatorial`, `equatorial_to_horizontal`,
  `greenwich_mean_sidereal_time`, `greenwich_apparent_sidereal_time`, `angular_separation`.
- Positions: `sun_position`, `moon_position`.
- Observer and atmosphere: `geocentric_observer`, `topocentric_equatorial`,
  `refraction_from_apparent`, `refraction_from_true`.
- Events: `rise_transit_set`, `sun_rise_set`, `twilight`, `moon_rise_set`.
- Illumination and phases: `phase_angle`, `illuminated_fraction`, `bright_limb_angle`,
  `moon_illumination`, `next_moon_quarter`.
- All 27 functions are available at the crate root. `f64`, `no_std`, no allocation, no unsafe code;
  transcendental math through the sole dependency `libm`.
- Generated fixtures cover route O (mpmath, 40 digits), independent checks, route X where available,
  and route P properties. The gate compares the [validation report](docs/validation-report.json)
  against fresh output; README records each function's largest route O error in tolerance units.
- Lint standard v1, fixture integrity checks, spec checks and the offline gate are included.
- Model accuracy is stated, not measured against an ephemeris: Sun about 0.01 degree, Moon about
  10 arcseconds. The owner performs the first publish; `publish = false` remains set.
