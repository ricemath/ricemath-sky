# Changelog

All notable changes to the Go module `ricemath.com/sky` are in this file.
The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`, for example `go/v0.1.2`.

## [0.1.2]

- First Go release.
- Time and calendar: `JulianDay`, `NewCalendarDate`, `DeltaT`, `TtFromUt1`, `Ut1FromTt`.
- Frames: `MeanObliquity`, `NewNutation`, `EclipticToEquatorial`, `EquatorialToHorizontal`, `GreenwichMeanSiderealTime`, `GreenwichApparentSiderealTime`, `AngularSeparation`.
- Positions: `NewSunPosition`, `NewMoonPosition`, `GeocentricObserver`, `TopocentricEquatorial`.
- Refraction: `RefractionFromApparent`, `RefractionFromTrue`.
- Events: `RiseTransitSet`, `SunRiseSet`, `NewTwilight`, `MoonRiseSet`.
- Phases: `PhaseAngle`, `IlluminatedFraction`, `BrightLimbAngle`, `NewMoonIllumination`, `NextMoonQuarter`, `EquinoxSolstice`.
- The version is the version of the Rust crate `ricemath-sky` that the package ports.
