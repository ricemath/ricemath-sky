package sky

import "math"

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.2"

const (
	// J2000 is the Julian day of 2000 January 1, 12 h TT.
	J2000 float64 = 2_451_545.0
	// DaysPerJulianCentury is the number of days in one Julian century.
	DaysPerJulianCentury float64 = 36_525.0
	// SecondsPerDay is the number of seconds in one day.
	SecondsPerDay float64 = 86_400.0
	// JDSpan is the accepted model range in days on either side of J2000.
	JDSpan float64 = 365_250.0
	// JDCalendarMin is -9999 January 1, 0 h in the proleptic Gregorian calendar.
	JDCalendarMin float64 = -1_930_999.5
	// JDCalendarEnd is the exclusive calendar limit, 10000 January 1, 0 h.
	JDCalendarEnd float64 = 5_373_484.5
	// EarthEquatorialRadiusKm is the Earth's equatorial radius in kilometers.
	EarthEquatorialRadiusKm float64 = 6_378.14
	// EarthFlattening is the flattening of the model's Earth ellipsoid.
	EarthFlattening float64 = 1.0 / 298.257
	// AstronomicalUnitKm is one astronomical unit in kilometers.
	AstronomicalUnitKm float64 = 149_597_870.7
	// SunRiseSetAltitude is the standard solar rise/set altitude in radians.
	SunRiseSetAltitude float64 = float64(-50.0/60.0) * (float64(math.Pi) / 180.0)
)
