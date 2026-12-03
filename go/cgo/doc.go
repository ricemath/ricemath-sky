// Package skycgo calls the Rust astronomy library through its C ABI. It needs cgo, a C compiler and target/release/libricemath_sky_capi.a.
// Build the library with cargo build --release -p ricemath-sky-capi. Calendar, coordinate, position, event and phase results and errors use sky types. Pure Go sky is the default; skycgo provides exact Rust results. Without cgo, only documentation builds.
//
// Only sky provides: DayOfWeek, DayOfYear, EquationOfTime, EquatorialToEcliptic, EquatorialToGalactic, EquinoxSolstice, GalacticToEquatorial, GregorianEaster, HorizontalToEquatorial, JdFromUnix, LunarShadowRadii, MoonHorizontal, MoonTopocentric, NextLunarEclipse, NextMoonApsis, NextMoonNode, NextSolarEclipse, NextSolarLongitude, ParallacticAngle, PrecessEquatorial, SunHorizontal, SunHourAngle, UnixFromJd.
package skycgo
