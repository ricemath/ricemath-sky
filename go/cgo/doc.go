// Package skycgo calls the Rust astronomy library through its C ABI.
// It requires cgo, a C compiler, and target/release/libricemath_sky_capi.a,
// built with cargo build --release -p ricemath-sky-capi before building Go.
// Signatures use sky's calendar, coordinate, position, event, phase and error types.
// The pure Go sky package is the default: it needs neither cgo nor a Rust build.
// Use skycgo when the exact Rust numerical results are required.
//
// Functions without a C ABI remain available only in sky:
// DayOfWeek, DayOfYear, EquationOfTime.
// EquatorialToEcliptic, EquatorialToGalactic, EquinoxSolstice.
// GalacticToEquatorial, GregorianEaster, HorizontalToEquatorial.
// JdFromUnix, LunarShadowRadii, MoonHorizontal.
// MoonTopocentric, NextLunarEclipse, NextMoonApsis.
// NextMoonNode, NextSolarEclipse, NextSolarLongitude.
// ParallacticAngle, PrecessEquatorial, SunHorizontal.
// SunHourAngle, UnixFromJd.
// With cgo disabled, this package contains documentation only.
package skycgo
