package sky

import "math"

// Equatorial is a unit-vector direction: right ascension [0, 2 pi), declination [-pi/2, pi/2], radians.
type Equatorial struct { RightAscension, Declination float64 }
// Horizontal is a unit-vector direction: north-through-east azimuth [0, 2 pi), altitude [-pi/2, pi/2], radians.
type Horizontal struct { Azimuth, Altitude float64 }
// Ecliptic is a unit-vector direction: longitude [0, 2 pi), latitude [-pi/2, pi/2], radians.
type Ecliptic struct { Longitude, Latitude float64 }
// HourAngleDeclination is a local unit-vector direction: west-positive hour angle [0, 2 pi), declination [-pi/2, pi/2], radians.
type HourAngleDeclination struct { HourAngle, Declination float64 }
// Nutation holds four-term longitude and obliquity corrections, radians.
type Nutation struct { Longitude, Obliquity float64 }
// Galactic is an IAU 1958 unit-vector direction: longitude [0, 2 pi), latitude [-pi/2, pi/2], radians.
type Galactic struct { Longitude, Latitude float64 }

const arcsec = math.Pi / 648000.0
func centuries(jd float64) float64 { return (jd-J2000)/DaysPerJulianCentury }

// MeanObliquity uses the IAU 1980 cubic (84381.448 - 46.8150 T - 0.00059 T² + 0.001813 T³) arcseconds, returned in radians.
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: jd_tt (finite, within JDSpan of J2000).
func MeanObliquity(jd_tt float64) (float64, error) {
if err := checkJd("jd_tt", jd_tt) err != nil { return 0, err }
    t := centuries(jd_tt)
    arcsec := ((0.001_813 * t - 0.000_59) * t - 46.815_0) * t + 84_381.448
    return arcsec * arcsec, nil
}

// NewNutation uses the four-term sine/cosine nutation series in radians (Omega, solar and lunar mean longitudes).
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: jd_tt (finite, within JDSpan of J2000).
func NewNutation(jd_tt float64) (Nutation, error) {
if err := checkJd("jd_tt", jd_tt) err != nil { return Nutation{}, err }
    t := centuries(jd_tt)
    omega := degToRad(((t / 450_000.0 + 0.002_070_8) * t - 1_934.136_261) * t + 125.044_52)
    sun := degToRad(36_000.769_8 * t + 280.466_5)
    moon := degToRad(481_267.881_3 * t + 218.316_5)
    s := math.Sin
    c := math.Cos
    dpsi :=
        -17.20 * s(omega) - 1.32 * s(2.0 * sun) - 0.23 * s(2.0 * moon) + 0.21 * s(2.0 * omega)
    deps := 9.20 * c(omega) + 0.57 * c(2.0 * sun) + 0.10 * c(2.0 * moon) - 0.09 * c(2.0 * omega)
    return Nutation {
        Longitude: dpsi * arcsec,
        Obliquity: deps * arcsec,
    }, nil
}

// EclipticToEquatorial uses the x-axis unit-vector rotation by obliquity; atan2 gives right ascension and declination in radians.
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: longitude (finite), latitude (finite, [-pi/2, pi/2]), obliquity (finite, [-pi/2, pi/2]).
func EclipticToEquatorial(longitude float64,
    latitude float64,
    obliquity float64) (Equatorial, error) {
if err := checkFinite("longitude", longitude) err != nil { return Equatorial{}, err }
    if err := checkLatitude("latitude", latitude) err != nil { return Equatorial{}, err }
    if err := checkLatitude("obliquity", obliquity) err != nil { return Equatorial{}, err }
    sl, cl := math.Sin(longitude), math.Cos(longitude)
    sb, cb := math.Sin(latitude), math.Cos(latitude)
    se, ce := math.Sin(obliquity), math.Cos(obliquity)
    x := cb * cl
    y := cb * sl * ce - sb * se
    z := sb * ce + cb * se * sl
    return Equatorial {
        RightAscension: wrapTau(math.Atan2(y, x)),
        Declination: math.Atan2(z, math.Hypot(x, y)),
    }, nil
}

// EquatorialToEcliptic uses the inverse x-axis unit-vector rotation by obliquity; atan2 gives longitude and latitude in radians.
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: right_ascension (finite), declination (finite, [-pi/2, pi/2]), obliquity (finite, [-pi/2, pi/2]).
func EquatorialToEcliptic(right_ascension float64,
    declination float64,
    obliquity float64) (Ecliptic, error) {
if err := checkFinite("right_ascension", right_ascension) err != nil { return Ecliptic{}, err }
    if err := checkLatitude("declination", declination) err != nil { return Ecliptic{}, err }
    if err := checkLatitude("obliquity", obliquity) err != nil { return Ecliptic{}, err }
    sa, ca := math.Sin(right_ascension), math.Cos(right_ascension)
    sd, cd := math.Sin(declination), math.Cos(declination)
    se, ce := math.Sin(obliquity), math.Cos(obliquity)
    x := cd * ca
    y := cd * sa * ce + sd * se
    z := sd * ce - cd * sa * se
    return Ecliptic {
        Longitude: wrapTau(math.Atan2(y, x)),
        Latitude: math.Atan2(z, math.Hypot(x, y)),
    }, nil
}

// EquatorialToHorizontal uses the local unit-vector rotation; atan2 gives north-through-east azimuth and altitude in radians.
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: hour_angle (finite), declination (finite, [-pi/2, pi/2]), latitude (finite, [-pi/2, pi/2]).
func EquatorialToHorizontal(hour_angle float64,
    declination float64,
    latitude float64) (Horizontal, error) {
if err := checkFinite("hour_angle", hour_angle) err != nil { return Horizontal{}, err }
    if err := checkLatitude("declination", declination) err != nil { return Horizontal{}, err }
    if err := checkLatitude("latitude", latitude) err != nil { return Horizontal{}, err }
    sh, ch := math.Sin(hour_angle), math.Cos(hour_angle)
    sd, cd := math.Sin(declination), math.Cos(declination)
    sp, cp := math.Sin(latitude), math.Cos(latitude)
    x := sd * cp - cd * sp * ch
    y := -cd * sh
    z := sp * sd + cp * cd * ch
    return Horizontal {
        Azimuth: wrapTau(math.Atan2(y, x)),
        Altitude: math.Atan2(z, math.Hypot(x, y)),
    }, nil
}

// HorizontalToEquatorial uses the inverse local unit-vector rotation; atan2 gives west-positive hour angle and declination in radians.
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: azimuth (finite), altitude (finite, [-pi/2, pi/2]), latitude (finite, [-pi/2, pi/2]).
func HorizontalToEquatorial(azimuth float64,
    altitude float64,
    latitude float64) (HourAngleDeclination, error) {
if err := checkFinite("azimuth", azimuth) err != nil { return HourAngleDeclination{}, err }
    if err := checkLatitude("altitude", altitude) err != nil { return HourAngleDeclination{}, err }
    if err := checkLatitude("latitude", latitude) err != nil { return HourAngleDeclination{}, err }
    sa, ca := math.Sin(azimuth), math.Cos(azimuth)
    sh, sp_alt := math.Sin(altitude), math.Cos(altitude)
    sp, cp := math.Sin(latitude), math.Cos(latitude)
    x := sp_alt * ca
    y := sp_alt * sa
    sd := cp * x + sp * sh
    ch_dec := -sp * x + cp * sh
    return HourAngleDeclination {
        HourAngle: wrapTau(math.Atan2(-y, ch_dec)),
        Declination: math.Atan2(sd, math.Hypot(y, ch_dec)),
    }, nil
}

// ParallacticAngle uses the atan2(sin H cos p, sin p cos d - cos p sin d cos H), radians.
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: hour_angle (finite), declination (finite, [-pi/2, pi/2]), latitude (finite, [-pi/2, pi/2]).
func ParallacticAngle(hour_angle float64, declination float64, latitude float64) (float64, error) {
if err := checkFinite("hour_angle", hour_angle) err != nil { return 0, err }
    if err := checkLatitude("declination", declination) err != nil { return 0, err }
    if err := checkLatitude("latitude", latitude) err != nil { return 0, err }
    sh, ch := math.Sin(hour_angle), math.Cos(hour_angle)
    sd, cd := math.Sin(declination), math.Cos(declination)
    sp, cp := math.Sin(latitude), math.Cos(latitude)
    return math.Atan2(sh * cp, sp * cd - cp * sd * ch), nil
}

// GreenwichMeanSiderealTime uses the IAU 1982 cubic with whole turns removed from 360 d, radians in [0, 2 pi).
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: jd_ut1 (finite, within JDSpan of J2000).
func GreenwichMeanSiderealTime(jd_ut1 float64) (float64, error) {
if err := checkJd("jd_ut1", jd_ut1) err != nil { return 0, err }
    d := jd_ut1 - J2000
    t := d / DaysPerJulianCentury
    fraction := d - math.Floor(d)
    theta := (280.460_618_37 + 360.0 * fraction)
        + 0.985_647_366_29 * d
        + t * t * (0.000_387_933 - t / 38_710_000.0)
    return wrapTau(degToRad(theta)), nil
}

// GreenwichApparentSiderealTime uses the mean sidereal time plus dpsi cos(eps0 + deps), radians in [0, 2 pi).
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: .
// InvalidInputError checks jd_ut1, then jd_tt, each finite and within JDSpan of J2000.
func GreenwichApparentSiderealTime(jd_ut1 float64, jd_tt float64) (float64, error) {
mean, err := GreenwichMeanSiderealTime(jd_ut1)
if err != nil { return 0, err }
    n, err := NewNutation(jd_tt)
if err != nil { return 0, err }
    eps := MeanObliquity(jd_tt)? + n.Obliquity
    return wrapTau(mean + n.Longitude * math.Cos(eps)), nil
}

// AngularSeparation uses the Vincenty atan2 of cross-product norm and dot product, radians in [0, pi].
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: ra1 (finite), dec1 (finite, [-pi/2, pi/2]), ra2 (finite), dec2 (finite, [-pi/2, pi/2]).
func AngularSeparation(ra1 float64, dec1 float64, ra2 float64, dec2 float64) (float64, error) {
if err := checkFinite("ra1", ra1) err != nil { return 0, err }
    if err := checkLatitude("dec1", dec1) err != nil { return 0, err }
    if err := checkFinite("ra2", ra2) err != nil { return 0, err }
    if err := checkLatitude("dec2", dec2) err != nil { return 0, err }
    da := ra2 - ra1
    s1, c1 := math.Sin(dec1), math.Cos(dec1)
    s2, c2 := math.Sin(dec2), math.Cos(dec2)
    sa, ca := math.Sin(da), math.Cos(da)
    num := math.Hypot(c2 * sa, c1 * s2 - s1 * c2 * ca)
    return math.Atan2(num, s1 * s2 + c1 * c2 * ca), nil
}

// PrecessEquatorial uses the IAU 1976 cubic precession angles and three unit-vector rotations, radians.
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: right_ascension (finite), declination (finite, [-pi/2, pi/2]), jd_tt_from (finite, within JDSpan of J2000), jd_tt_to (finite, within JDSpan of J2000).
func PrecessEquatorial(right_ascension float64,
    declination float64,
    jd_tt_from float64,
    jd_tt_to float64) (Equatorial, error) {
if err := checkFinite("right_ascension", right_ascension) err != nil { return Equatorial{}, err }
    if err := checkLatitude("declination", declination) err != nil { return Equatorial{}, err }
    if err := checkJd("jd_tt_from", jd_tt_from) err != nil { return Equatorial{}, err }
    if err := checkJd("jd_tt_to", jd_tt_to) err != nil { return Equatorial{}, err }
    t0 := centuries(jd_tt_from)
    t := centuries(jd_tt_to) - t0
    base := (-0.000_139 * t0 + 1.396_56) * t0 + 2_306.218_1
    zeta := (((0.017_998 * t + (0.301_88 - 0.000_344 * t0)) * t) + base) * t * arcsec
    z := (((0.018_203 * t + (1.094_68 + 0.000_066 * t0)) * t) + base) * t * arcsec
    theta_base := (-0.000_217 * t0 - 0.853_30) * t0 + 2_004.310_9
    theta := (((-0.041_833 * t - (0.426_65 + 0.000_217 * t0)) * t) + theta_base) * t * arcsec
    sd, cd := math.Sin(declination), math.Cos(declination)
    a := right_ascension + zeta
    x1, y1, z1 := cd * math.Cos(a), cd * math.Sin(a), sd
    st, ct := math.Sin(theta), math.Cos(theta)
    x2, z2 := ct * x1 - st * z1, st * x1 + ct * z1
    sz, cz := math.Sin(z), math.Cos(z)
    x3 := cz * x2 - sz * y1
    y3 := sz * x2 + cz * y1
    return Equatorial {
        RightAscension: wrapTau(math.Atan2(y3, x3)),
        Declination: math.Atan2(z2, math.Hypot(x3, y3)),
    }, nil
}

// EquatorialToGalactic uses the IAU 1958 unit-vector rotation with pole (192.85948, 27.12825) degrees and NCP longitude 122.93192 degrees, returned in radians.
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: right_ascension (finite), declination (finite, [-pi/2, pi/2]).
func EquatorialToGalactic(right_ascension float64, declination float64) (Galactic, error) {
if err := checkFinite("right_ascension", right_ascension) err != nil { return Galactic{}, err }
    if err := checkLatitude("declination", declination) err != nil { return Galactic{}, err }
    ap := degToRad(192.859_48)
    dp := degToRad(27.128_25)
    sd, cd := math.Sin(declination), math.Cos(declination)
    da := right_ascension - ap
    x1, y1, z1 := cd * math.Cos(da), cd * math.Sin(da), sd
    sp, cp := math.Sin(dp), math.Cos(dp)
    x2 := x1 * sp - z1 * cp
    z2 := x1 * cp + z1 * sp
    return Galactic {
        Longitude: wrapTau(degToRad(122.931_92) - math.Atan2(y1, -x2)),
        Latitude: math.Atan2(z2, math.Hypot(x2, y1)),
    }, nil
}

// GalacticToEquatorial uses the inverse IAU 1958 unit-vector rotation to J2000.0 equatorial coordinates, radians.
// Inputs are radians except TT/UT1 Julian days. InvalidInputError checks, in order: longitude (finite), latitude (finite, [-pi/2, pi/2]).
func GalacticToEquatorial(longitude float64, latitude float64) (Equatorial, error) {
if err := checkFinite("longitude", longitude) err != nil { return Equatorial{}, err }
    if err := checkLatitude("latitude", latitude) err != nil { return Equatorial{}, err }
    ap := degToRad(192.859_48)
    dp := degToRad(27.128_25)
    phi := degToRad(122.931_92) - longitude
    sb, cb := math.Sin(latitude), math.Cos(latitude)
    x2, y2, z2 := -cb * math.Cos(phi), cb * math.Sin(phi), sb
    sp, cp := math.Sin(dp), math.Cos(dp)
    x1 := x2 * sp + z2 * cp
    z1 := z2 * sp - x2 * cp
    sa, ca := math.Sin(ap), math.Cos(ap)
    x := x1 * ca - y2 * sa
    y := x1 * sa + y2 * ca
    return Equatorial {
        RightAscension: wrapTau(math.Atan2(y, x)),
        Declination: math.Atan2(z1, math.Hypot(x, y)),
    }, nil
}
