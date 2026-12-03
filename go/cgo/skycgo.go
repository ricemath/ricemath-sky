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
typedef call_result (*fn1)(double a0);
static inline call_result invoke1(fn1 fn, double a0) { return fn(a0); }
typedef call_result (*fn2)(double a0, double a1);
static inline call_result invoke2(fn2 fn, double a0, double a1) { return fn(a0, a1); }
typedef call_result (*fn3)(double a0, double a1, double a2);
static inline call_result invoke3(fn3 fn, double a0, double a1, double a2) { return fn(a0, a1, a2); }
typedef call_result (*fn4)(double a0, double a1, double a2, double a3);
static inline call_result invoke4(fn4 fn, double a0, double a1, double a2, double a3) { return fn(a0, a1, a2, a3); }
typedef call_result (*fn6)(double a0, double a1, double a2, double a3, double a4, double a5);
static inline call_result invoke6(fn6 fn, double a0, double a1, double a2, double a3, double a4, double a5) { return fn(a0, a1, a2, a3, a4, a5); }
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

func bind1[T any](fn C.fn1) func(float64) (T, error) {
	return func(a0 float64) (T, error) { return call[T](C.invoke1(fn, real(a0))) }
}

func bind2[T any](fn C.fn2) func(float64, float64) (T, error) {
	return func(a0, a1 float64) (T, error) { return call[T](C.invoke2(fn, real(a0), real(a1))) }
}

func bind3[T any](fn C.fn3) func(float64, float64, float64) (T, error) {
	return func(a0, a1, a2 float64) (T, error) { return call[T](C.invoke3(fn, real(a0), real(a1), real(a2))) }
}

func bind4[T any](fn C.fn4) func(float64, float64, float64, float64) (T, error) {
	return func(a0, a1, a2, a3 float64) (T, error) {
		return call[T](C.invoke4(fn, real(a0), real(a1), real(a2), real(a3)))
	}
}

func bind6[T any](fn C.fn6) func(float64, float64, float64, float64, float64, float64) (T, error) {
	return func(a0, a1, a2, a3, a4, a5 float64) (T, error) {
		return call[T](C.invoke6(fn, real(a0), real(a1), real(a2), real(a3), real(a4), real(a5)))
	}
}

var (
	// NewCalendarDate calls Rust; see sky.NewCalendarDate.
	NewCalendarDate = bind1[sky.CalendarDate](C.fn1(C.b_calendar_date))
	// DeltaT calls Rust; see sky.DeltaT.
	DeltaT = bind1[float64](C.fn1(C.b_delta_t))
	// TtFromUt1 calls Rust; see sky.TtFromUt1.
	TtFromUt1 = bind2[float64](C.fn2(C.b_tt_from_ut1))
	// Ut1FromTt calls Rust; see sky.Ut1FromTt.
	Ut1FromTt = bind2[float64](C.fn2(C.b_ut1_from_tt))
	// MeanObliquity calls Rust; see sky.MeanObliquity.
	MeanObliquity = bind1[float64](C.fn1(C.b_mean_obliquity))
	// NewNutation calls Rust; see sky.NewNutation.
	NewNutation = bind1[sky.Nutation](C.fn1(C.b_nutation))
	// EclipticToEquatorial calls Rust; see sky.EclipticToEquatorial.
	EclipticToEquatorial = bind3[sky.Equatorial](C.fn3(C.b_ecliptic_to_equatorial))
	// EquatorialToHorizontal calls Rust; see sky.EquatorialToHorizontal.
	EquatorialToHorizontal = bind3[sky.Horizontal](C.fn3(C.b_equatorial_to_horizontal))
	// GreenwichMeanSiderealTime calls Rust; see sky.GreenwichMeanSiderealTime.
	GreenwichMeanSiderealTime = bind1[float64](C.fn1(C.b_greenwich_mean_sidereal_time))
	// GreenwichApparentSiderealTime calls Rust; see sky.GreenwichApparentSiderealTime.
	GreenwichApparentSiderealTime = bind2[float64](C.fn2(C.b_greenwich_apparent_sidereal_time))
	// AngularSeparation calls Rust; see sky.AngularSeparation.
	AngularSeparation = bind4[float64](C.fn4(C.b_angular_separation))
	// NewSunPosition calls Rust; see sky.NewSunPosition.
	NewSunPosition = bind1[sky.SunPosition](C.fn1(C.b_sun_position))
	// NewMoonPosition calls Rust; see sky.NewMoonPosition.
	NewMoonPosition = bind1[sky.MoonPosition](C.fn1(C.b_moon_position))
	// GeocentricObserver calls Rust; see sky.GeocentricObserver.
	GeocentricObserver = bind2[sky.ObserverPosition](C.fn2(C.b_geocentric_observer))
	// TopocentricEquatorial calls Rust; see sky.TopocentricEquatorial.
	TopocentricEquatorial = bind6[sky.Equatorial](C.fn6(C.b_topocentric_equatorial))
	// RefractionFromApparent calls Rust; see sky.RefractionFromApparent.
	RefractionFromApparent = bind3[float64](C.fn3(C.b_refraction_from_apparent))
	// RefractionFromTrue calls Rust; see sky.RefractionFromTrue.
	RefractionFromTrue = bind3[float64](C.fn3(C.b_refraction_from_true))
	// PhaseAngle calls Rust; see sky.PhaseAngle.
	PhaseAngle = bind3[float64](C.fn3(C.b_phase_angle))
	// IlluminatedFraction calls Rust; see sky.IlluminatedFraction.
	IlluminatedFraction = bind1[float64](C.fn1(C.b_illuminated_fraction))
	// BrightLimbAngle calls Rust; see sky.BrightLimbAngle.
	BrightLimbAngle = bind4[float64](C.fn4(C.b_bright_limb_angle))
	// NewMoonIllumination calls Rust; see sky.NewMoonIllumination.
	NewMoonIllumination = bind1[sky.MoonIllumination](C.fn1(C.b_moon_illumination))
	// NextMoonQuarter calls Rust; see sky.NextMoonQuarter.
	NextMoonQuarter = bind1[sky.MoonQuarter](C.fn1(C.b_next_moon_quarter))
	// SunRiseSet calls Rust; see sky.SunRiseSet.
	SunRiseSet = bind4[sky.DayEvents](C.fn4(C.b_sun_rise_set))
	// MoonRiseSet calls Rust; see sky.MoonRiseSet.
	MoonRiseSet = bind4[sky.DayEvents](C.fn4(C.b_moon_rise_set))
)

// NewTwilight calls Rust; see sky.NewTwilight.
func NewTwilight(a, b, c, d float64, e sky.Twilight) (sky.DayEvents, error) {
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
