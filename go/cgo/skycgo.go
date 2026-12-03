//go:build cgo

package skycgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_sky_capi.a -ldl -lpthread -lm
#include "ricemath_sky.h"
typedef struct { double scalar; rm_sky_calendar_date_values calendar_date_values; rm_sky_nutation_values nutation_values; rm_sky_equatorial equatorial; rm_sky_horizontal horizontal; rm_sky_sun_position_values sun_position_values; rm_sky_moon_position_values moon_position_values; rm_sky_observer_position observer_position; rm_sky_moon_illumination_values moon_illumination_values; rm_sky_moon_quarter moon_quarter; rm_sky_day_events day_events; int32_t code; rm_sky_error_detail detail; } call_result;
#define WRAP(name, params, args) static inline call_result b_##name params { call_result r = {0}; r.code = rm_sky_##name args; return r; }
WRAP(calendar_date, (double jd), (jd, &r.calendar_date_values, &r.detail))
WRAP(delta_t, (double year), (year, &r.scalar, &r.detail))
WRAP(tt_from_ut1, (double jdUt1, double deltaT), (jdUt1, deltaT, &r.scalar, &r.detail))
WRAP(ut1_from_tt, (double jdTt, double deltaT), (jdTt, deltaT, &r.scalar, &r.detail))
WRAP(mean_obliquity, (double jdTt), (jdTt, &r.scalar, &r.detail))
WRAP(nutation, (double jdTt), (jdTt, &r.nutation_values, &r.detail))
WRAP(ecliptic_to_equatorial, (double longitude, double latitude, double obliquity), (longitude, latitude, obliquity, &r.equatorial, &r.detail))
WRAP(equatorial_to_horizontal, (double hourAngle, double declination, double latitude), (hourAngle, declination, latitude, &r.horizontal, &r.detail))
WRAP(greenwich_mean_sidereal_time, (double jdUt1), (jdUt1, &r.scalar, &r.detail))
WRAP(greenwich_apparent_sidereal_time, (double jdUt1, double jdTt), (jdUt1, jdTt, &r.scalar, &r.detail))
WRAP(angular_separation, (double ra1, double dec1, double ra2, double dec2), (ra1, dec1, ra2, dec2, &r.scalar, &r.detail))
WRAP(sun_position, (double jdTt), (jdTt, &r.sun_position_values, &r.detail))
WRAP(moon_position, (double jdTt), (jdTt, &r.moon_position_values, &r.detail))
WRAP(geocentric_observer, (double latitude, double heightM), (latitude, heightM, &r.observer_position, &r.detail))
WRAP(topocentric_equatorial, (double rightAscension, double declination, double distanceKm, double latitude, double heightM, double localSiderealTime), (rightAscension, declination, distanceKm, latitude, heightM, localSiderealTime, &r.equatorial, &r.detail))
WRAP(refraction_from_apparent, (double altitude, double pressureHpa, double temperatureC), (altitude, pressureHpa, temperatureC, &r.scalar, &r.detail))
WRAP(refraction_from_true, (double altitude, double pressureHpa, double temperatureC), (altitude, pressureHpa, temperatureC, &r.scalar, &r.detail))
WRAP(phase_angle, (double elongation, double sunDistanceKm, double moonDistanceKm), (elongation, sunDistanceKm, moonDistanceKm, &r.scalar, &r.detail))
WRAP(illuminated_fraction, (double phaseAngle), (phaseAngle, &r.scalar, &r.detail))
WRAP(bright_limb_angle, (double sunRightAscension, double sunDeclination, double moonRightAscension, double moonDeclination), (sunRightAscension, sunDeclination, moonRightAscension, moonDeclination, &r.scalar, &r.detail))
WRAP(moon_illumination, (double jdTt), (jdTt, &r.moon_illumination_values, &r.detail))
WRAP(next_moon_quarter, (double jdTt), (jdTt, &r.moon_quarter, &r.detail))
WRAP(sun_rise_set, (double jdUt1Start, double deltaT, double latitude, double longitude), (jdUt1Start, deltaT, latitude, longitude, &r.day_events, &r.detail))
WRAP(moon_rise_set, (double jdUt1Start, double deltaT, double latitude, double longitude), (jdUt1Start, deltaT, latitude, longitude, &r.day_events, &r.detail))
WRAP(twilight, (double jdUt1Start, double deltaT, double latitude, double longitude, int32_t kind), (jdUt1Start, deltaT, latitude, longitude, kind, &r.day_events, &r.detail))
WRAP(julian_day, (int32_t year, uint32_t month, double day), (year, month, day, &r.scalar, &r.detail))
extern int32_t goSkyBody(void *, double, rm_sky_body_state *);
static inline call_result call_events(double start, double dt, double lat, double lon, uintptr_t handle) {
    call_result r = {0};
    r.code = rm_sky_rise_transit_set(start, dt, lat, lon, goSkyBody, &handle, &r.day_events, &r.detail);
    return r;
}
*/
import "C"

import (
	"fmt"
	"runtime/cgo"

	sky "github.com/ricemath/ricemath-sky-rust/go"
)

func statusError(code C.int32_t, d *C.rm_sky_error_detail) error {
	if code == C.RM_SKY_OK {
		return nil
	}
	field, reason := C.GoString(&d.field[0]), C.GoString(&d.reason[0])
	switch C.rm_sky_error_kind(code) {
	case C.RM_SKY_INVALID_INPUT:
		return &sky.InvalidInputError{Name: field, Reason: reason}
	case C.RM_SKY_NO_VALUE:
		return &sky.NoValueError{Reason: reason}
	case C.RM_SKY_NO_CONVERGENCE:
		return &sky.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("skycgo: %s (status %d, argument %d): %s", C.GoString(C.rm_sky_error_kind_name(code)), int32(code), int32(code)/256-1, reason)
	}
}

func real(v float64) C.double { return C.double(v) }
func call[T any](r C.call_result) (v T, err error) {
	if err = statusError(r.code, &r.detail); err != nil {
		return v, err
	}
	switch out := any(&v).(type) {
	case *float64:
		*out = float64(r.scalar)
	case *sky.CalendarDate:
		*out = sky.CalendarDate{Year: int32(r.calendar_date_values.year), Month: uint32(r.calendar_date_values.month), Day: float64(r.calendar_date_values.day)}
	case *sky.Nutation:
		*out = sky.Nutation{Longitude: float64(r.nutation_values.longitude), Obliquity: float64(r.nutation_values.obliquity)}
	case *sky.Equatorial:
		*out = sky.Equatorial{RightAscension: float64(r.equatorial.right_ascension), Declination: float64(r.equatorial.declination)}
	case *sky.Horizontal:
		*out = sky.Horizontal{Azimuth: float64(r.horizontal.azimuth), Altitude: float64(r.horizontal.altitude)}
	case *sky.SunPosition:
		*out = sky.SunPosition{TrueLongitude: float64(r.sun_position_values.true_longitude), ApparentLongitude: float64(r.sun_position_values.apparent_longitude), Distance: float64(r.sun_position_values.distance), RightAscension: float64(r.sun_position_values.right_ascension), Declination: float64(r.sun_position_values.declination)}
	case *sky.MoonPosition:
		*out = sky.MoonPosition{Longitude: float64(r.moon_position_values.longitude), Latitude: float64(r.moon_position_values.latitude), Distance: float64(r.moon_position_values.distance), Parallax: float64(r.moon_position_values.parallax), ApparentLongitude: float64(r.moon_position_values.apparent_longitude), RightAscension: float64(r.moon_position_values.right_ascension), Declination: float64(r.moon_position_values.declination)}
	case *sky.ObserverPosition:
		*out = sky.ObserverPosition{RhoSin: float64(r.observer_position.rho_sin), RhoCos: float64(r.observer_position.rho_cos)}
	case *sky.MoonIllumination:
		*out = sky.MoonIllumination{Elongation: float64(r.moon_illumination_values.elongation), PhaseAngle: float64(r.moon_illumination_values.phase_angle), IlluminatedFraction: float64(r.moon_illumination_values.illuminated_fraction)}
	case *sky.MoonQuarter:
		*out = sky.MoonQuarter{Quarter: sky.Quarter(r.moon_quarter.quarter), JdTt: float64(r.moon_quarter.jd_tt)}
	case *sky.DayEvents:
		*out = events(r.day_events)
	}
	return v, nil
}

func optional(v C.double, present C.int32_t) *float64 {
	if present == 0 {
		return nil
	}
	n := float64(v)
	return &n
}

func events(v C.rm_sky_day_events) sky.DayEvents {
	return sky.DayEvents{Rise: optional(v.rise, v.has_rise), Transit: optional(v.transit, v.has_transit), Set: optional(v.set, v.has_set)}
}

// NewCalendarDate calls Rust; see sky.NewCalendarDate.
func NewCalendarDate(a float64) (sky.CalendarDate, error) {
	return call[sky.CalendarDate](C.b_calendar_date(real(a)))
}

// DeltaT calls Rust; see sky.DeltaT.
func DeltaT(a float64) (float64, error) { return call[float64](C.b_delta_t(real(a))) }

// TtFromUt1 calls Rust; see sky.TtFromUt1.
func TtFromUt1(a float64, b float64) (float64, error) {
	return call[float64](C.b_tt_from_ut1(real(a), real(b)))
}

// Ut1FromTt calls Rust; see sky.Ut1FromTt.
func Ut1FromTt(a float64, b float64) (float64, error) {
	return call[float64](C.b_ut1_from_tt(real(a), real(b)))
}

// MeanObliquity calls Rust; see sky.MeanObliquity.
func MeanObliquity(a float64) (float64, error) { return call[float64](C.b_mean_obliquity(real(a))) }

// NewNutation calls Rust; see sky.NewNutation.
func NewNutation(a float64) (sky.Nutation, error) { return call[sky.Nutation](C.b_nutation(real(a))) }

// EclipticToEquatorial calls Rust; see sky.EclipticToEquatorial.
func EclipticToEquatorial(a float64, b float64, c float64) (sky.Equatorial, error) {
	return call[sky.Equatorial](C.b_ecliptic_to_equatorial(real(a), real(b), real(c)))
}

// EquatorialToHorizontal calls Rust; see sky.EquatorialToHorizontal.
func EquatorialToHorizontal(a float64, b float64, c float64) (sky.Horizontal, error) {
	return call[sky.Horizontal](C.b_equatorial_to_horizontal(real(a), real(b), real(c)))
}

// GreenwichMeanSiderealTime calls Rust; see sky.GreenwichMeanSiderealTime.
func GreenwichMeanSiderealTime(a float64) (float64, error) {
	return call[float64](C.b_greenwich_mean_sidereal_time(real(a)))
}

// GreenwichApparentSiderealTime calls Rust; see sky.GreenwichApparentSiderealTime.
func GreenwichApparentSiderealTime(a float64, b float64) (float64, error) {
	return call[float64](C.b_greenwich_apparent_sidereal_time(real(a), real(b)))
}

// AngularSeparation calls Rust; see sky.AngularSeparation.
func AngularSeparation(a float64, b float64, c float64, d float64) (float64, error) {
	return call[float64](C.b_angular_separation(real(a), real(b), real(c), real(d)))
}

// NewSunPosition calls Rust; see sky.NewSunPosition.
func NewSunPosition(a float64) (sky.SunPosition, error) {
	return call[sky.SunPosition](C.b_sun_position(real(a)))
}

// NewMoonPosition calls Rust; see sky.NewMoonPosition.
func NewMoonPosition(a float64) (sky.MoonPosition, error) {
	return call[sky.MoonPosition](C.b_moon_position(real(a)))
}

// GeocentricObserver calls Rust; see sky.GeocentricObserver.
func GeocentricObserver(a float64, b float64) (sky.ObserverPosition, error) {
	return call[sky.ObserverPosition](C.b_geocentric_observer(real(a), real(b)))
}

// TopocentricEquatorial calls Rust; see sky.TopocentricEquatorial.
func TopocentricEquatorial(a float64, b float64, c float64, d float64, e float64, f float64) (sky.Equatorial, error) {
	return call[sky.Equatorial](C.b_topocentric_equatorial(real(a), real(b), real(c), real(d), real(e), real(f)))
}

// RefractionFromApparent calls Rust; see sky.RefractionFromApparent.
func RefractionFromApparent(a float64, b float64, c float64) (float64, error) {
	return call[float64](C.b_refraction_from_apparent(real(a), real(b), real(c)))
}

// RefractionFromTrue calls Rust; see sky.RefractionFromTrue.
func RefractionFromTrue(a float64, b float64, c float64) (float64, error) {
	return call[float64](C.b_refraction_from_true(real(a), real(b), real(c)))
}

// PhaseAngle calls Rust; see sky.PhaseAngle.
func PhaseAngle(a float64, b float64, c float64) (float64, error) {
	return call[float64](C.b_phase_angle(real(a), real(b), real(c)))
}

// IlluminatedFraction calls Rust; see sky.IlluminatedFraction.
func IlluminatedFraction(a float64) (float64, error) {
	return call[float64](C.b_illuminated_fraction(real(a)))
}

// BrightLimbAngle calls Rust; see sky.BrightLimbAngle.
func BrightLimbAngle(a float64, b float64, c float64, d float64) (float64, error) {
	return call[float64](C.b_bright_limb_angle(real(a), real(b), real(c), real(d)))
}

// NewMoonIllumination calls Rust; see sky.NewMoonIllumination.
func NewMoonIllumination(a float64) (sky.MoonIllumination, error) {
	return call[sky.MoonIllumination](C.b_moon_illumination(real(a)))
}

// NextMoonQuarter calls Rust; see sky.NextMoonQuarter.
func NextMoonQuarter(a float64) (sky.MoonQuarter, error) {
	return call[sky.MoonQuarter](C.b_next_moon_quarter(real(a)))
}

// SunRiseSet calls Rust; see sky.SunRiseSet.
func SunRiseSet(a float64, b float64, c float64, d float64) (sky.DayEvents, error) {
	return call[sky.DayEvents](C.b_sun_rise_set(real(a), real(b), real(c), real(d)))
}

// MoonRiseSet calls Rust; see sky.MoonRiseSet.
func MoonRiseSet(a float64, b float64, c float64, d float64) (sky.DayEvents, error) {
	return call[sky.DayEvents](C.b_moon_rise_set(real(a), real(b), real(c), real(d)))
}

// NewTwilight calls Rust; see sky.NewTwilight.
func NewTwilight(a float64, b float64, c float64, d float64, e sky.Twilight) (sky.DayEvents, error) {
	return call[sky.DayEvents](C.b_twilight(real(a), real(b), real(c), real(d), C.int32_t(e)))
}

// JulianDay calls Rust; see sky.JulianDay.
func JulianDay(a int32, b uint32, c float64) (float64, error) {
	return call[float64](C.b_julian_day(C.int32_t(a), C.uint32_t(b), real(c)))
}

// RiseTransitSet searches a UT1 day using a Go body callback receiving TT days.
// Callback errors propagate unchanged; a callback panic resumes after returning from C.
func RiseTransitSet(jdUt1Start, deltaT, latitude, longitude float64, body func(float64) (sky.BodyState, error)) (sky.DayEvents, error) {
	state := &callbackState{body: body}
	handle := cgo.NewHandle(state)
	defer handle.Delete()
	r := C.call_events(C.double(jdUt1Start), C.double(deltaT), C.double(latitude), C.double(longitude), C.uintptr_t(handle))
	if state.panicked {
		panic(state.panicValue)
	}
	if state.err != nil {
		return sky.DayEvents{}, state.err
	}
	return call[sky.DayEvents](r)
}
