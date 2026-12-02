//go:build cgo

package skycgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_sky_capi.a -ldl -lpthread -lm
#include "ricemath_sky.h"
typedef struct { double value; int32_t code; rm_sky_error_detail detail; } scalar_result;
#define WRAP_SCALAR(name, params, args) static inline scalar_result call_##name params { scalar_result r = {0}; r.code = name args; return r; }
#define WRAP(name, type, params, args) typedef struct { type value; int32_t code; rm_sky_error_detail detail; } result_##name; static inline result_##name call_##name params { result_##name r = {0}; r.code = name args; return r; }
WRAP(rm_sky_calendar_date, rm_sky_calendar_date_values, (double jd), (jd, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_delta_t, (double year), (year, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_tt_from_ut1, (double jdUt1, double deltaT), (jdUt1, deltaT, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_ut1_from_tt, (double jdTt, double deltaT), (jdTt, deltaT, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_mean_obliquity, (double jdTt), (jdTt, &r.value, &r.detail))
WRAP(rm_sky_nutation, rm_sky_nutation_values, (double jdTt), (jdTt, &r.value, &r.detail))
WRAP(rm_sky_ecliptic_to_equatorial, rm_sky_equatorial, (double longitude, double latitude, double obliquity), (longitude, latitude, obliquity, &r.value, &r.detail))
WRAP(rm_sky_equatorial_to_horizontal, rm_sky_horizontal, (double hourAngle, double declination, double latitude), (hourAngle, declination, latitude, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_greenwich_mean_sidereal_time, (double jdUt1), (jdUt1, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_greenwich_apparent_sidereal_time, (double jdUt1, double jdTt), (jdUt1, jdTt, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_angular_separation, (double ra1, double dec1, double ra2, double dec2), (ra1, dec1, ra2, dec2, &r.value, &r.detail))
WRAP(rm_sky_sun_position, rm_sky_sun_position_values, (double jdTt), (jdTt, &r.value, &r.detail))
WRAP(rm_sky_moon_position, rm_sky_moon_position_values, (double jdTt), (jdTt, &r.value, &r.detail))
WRAP(rm_sky_geocentric_observer, rm_sky_observer_position, (double latitude, double heightM), (latitude, heightM, &r.value, &r.detail))
WRAP(rm_sky_topocentric_equatorial, rm_sky_equatorial, (double rightAscension, double declination, double distanceKm, double latitude, double heightM, double localSiderealTime), (rightAscension, declination, distanceKm, latitude, heightM, localSiderealTime, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_refraction_from_apparent, (double altitude, double pressureHpa, double temperatureC), (altitude, pressureHpa, temperatureC, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_refraction_from_true, (double altitude, double pressureHpa, double temperatureC), (altitude, pressureHpa, temperatureC, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_phase_angle, (double elongation, double sunDistanceKm, double moonDistanceKm), (elongation, sunDistanceKm, moonDistanceKm, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_illuminated_fraction, (double phaseAngle), (phaseAngle, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_bright_limb_angle, (double sunRightAscension, double sunDeclination, double moonRightAscension, double moonDeclination), (sunRightAscension, sunDeclination, moonRightAscension, moonDeclination, &r.value, &r.detail))
WRAP(rm_sky_moon_illumination, rm_sky_moon_illumination_values, (double jdTt), (jdTt, &r.value, &r.detail))
WRAP(rm_sky_next_moon_quarter, rm_sky_moon_quarter, (double jdTt), (jdTt, &r.value, &r.detail))
WRAP(rm_sky_sun_rise_set, rm_sky_day_events, (double jdUt1Start, double deltaT, double latitude, double longitude), (jdUt1Start, deltaT, latitude, longitude, &r.value, &r.detail))
WRAP(rm_sky_moon_rise_set, rm_sky_day_events, (double jdUt1Start, double deltaT, double latitude, double longitude), (jdUt1Start, deltaT, latitude, longitude, &r.value, &r.detail))
WRAP(rm_sky_twilight, rm_sky_day_events, (double jdUt1Start, double deltaT, double latitude, double longitude, int32_t kind), (jdUt1Start, deltaT, latitude, longitude, kind, &r.value, &r.detail))
WRAP_SCALAR(rm_sky_julian_day, (int32_t year, uint32_t month, double day), (year, month, day, &r.value, &r.detail))
extern int32_t goSkyBody(void *, double, rm_sky_body_state *);
static inline int32_t call_events(double start, double dt, double lat, double lon,
    uintptr_t handle, rm_sky_day_events *out, rm_sky_error_detail *detail) {
    return rm_sky_rise_transit_set(start, dt, lat, lon, goSkyBody, &handle, out, detail);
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

func result[T any](value T, code C.int32_t, d *C.rm_sky_error_detail) (T, error) {
	if err := statusError(code, d); err != nil {
		var zero T
		return zero, err
	}
	return value, nil
}

func scalar(r C.scalar_result) (float64, error) {
	return result(float64(r.value), r.code, &r.detail)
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

// NewCalendarDate calls Rust; units and errors match sky.NewCalendarDate.
func NewCalendarDate(jd float64) (sky.CalendarDate, error) {
	r := C.call_rm_sky_calendar_date(C.double(jd))
	return result(sky.CalendarDate{Year: int32(r.value.year), Month: uint32(r.value.month), Day: float64(r.value.day)}, r.code, &r.detail)
}

// DeltaT calls Rust; units and errors match sky.DeltaT.
func DeltaT(year float64) (float64, error) { return scalar(C.call_rm_sky_delta_t(C.double(year))) }

// TtFromUt1 calls Rust; units and errors match sky.TtFromUt1.
func TtFromUt1(jdUt1 float64, deltaT float64) (float64, error) {
	return scalar(C.call_rm_sky_tt_from_ut1(C.double(jdUt1), C.double(deltaT)))
}

// Ut1FromTt calls Rust; units and errors match sky.Ut1FromTt.
func Ut1FromTt(jdTt float64, deltaT float64) (float64, error) {
	return scalar(C.call_rm_sky_ut1_from_tt(C.double(jdTt), C.double(deltaT)))
}

// MeanObliquity calls Rust; units and errors match sky.MeanObliquity.
func MeanObliquity(jdTt float64) (float64, error) {
	return scalar(C.call_rm_sky_mean_obliquity(C.double(jdTt)))
}

// NewNutation calls Rust; units and errors match sky.NewNutation.
func NewNutation(jdTt float64) (sky.Nutation, error) {
	r := C.call_rm_sky_nutation(C.double(jdTt))
	return result(sky.Nutation{Longitude: float64(r.value.longitude), Obliquity: float64(r.value.obliquity)}, r.code, &r.detail)
}

// EclipticToEquatorial calls Rust; units and errors match sky.EclipticToEquatorial.
func EclipticToEquatorial(longitude float64, latitude float64, obliquity float64) (sky.Equatorial, error) {
	r := C.call_rm_sky_ecliptic_to_equatorial(C.double(longitude), C.double(latitude), C.double(obliquity))
	return result(sky.Equatorial{RightAscension: float64(r.value.right_ascension), Declination: float64(r.value.declination)}, r.code, &r.detail)
}

// EquatorialToHorizontal calls Rust; units and errors match sky.EquatorialToHorizontal.
func EquatorialToHorizontal(hourAngle float64, declination float64, latitude float64) (sky.Horizontal, error) {
	r := C.call_rm_sky_equatorial_to_horizontal(C.double(hourAngle), C.double(declination), C.double(latitude))
	return result(sky.Horizontal{Azimuth: float64(r.value.azimuth), Altitude: float64(r.value.altitude)}, r.code, &r.detail)
}

// GreenwichMeanSiderealTime calls Rust; units and errors match sky.GreenwichMeanSiderealTime.
func GreenwichMeanSiderealTime(jdUt1 float64) (float64, error) {
	return scalar(C.call_rm_sky_greenwich_mean_sidereal_time(C.double(jdUt1)))
}

// GreenwichApparentSiderealTime calls Rust; units and errors match sky.GreenwichApparentSiderealTime.
func GreenwichApparentSiderealTime(jdUt1 float64, jdTt float64) (float64, error) {
	return scalar(C.call_rm_sky_greenwich_apparent_sidereal_time(C.double(jdUt1), C.double(jdTt)))
}

// AngularSeparation calls Rust; units and errors match sky.AngularSeparation.
func AngularSeparation(ra1 float64, dec1 float64, ra2 float64, dec2 float64) (float64, error) {
	return scalar(C.call_rm_sky_angular_separation(C.double(ra1), C.double(dec1), C.double(ra2), C.double(dec2)))
}

// NewSunPosition calls Rust; units and errors match sky.NewSunPosition.
func NewSunPosition(jdTt float64) (sky.SunPosition, error) {
	r := C.call_rm_sky_sun_position(C.double(jdTt))
	return result(sky.SunPosition{TrueLongitude: float64(r.value.true_longitude), ApparentLongitude: float64(r.value.apparent_longitude), Distance: float64(r.value.distance), RightAscension: float64(r.value.right_ascension), Declination: float64(r.value.declination)}, r.code, &r.detail)
}

// NewMoonPosition calls Rust; units and errors match sky.NewMoonPosition.
func NewMoonPosition(jdTt float64) (sky.MoonPosition, error) {
	r := C.call_rm_sky_moon_position(C.double(jdTt))
	return result(sky.MoonPosition{Longitude: float64(r.value.longitude), Latitude: float64(r.value.latitude), Distance: float64(r.value.distance), Parallax: float64(r.value.parallax), ApparentLongitude: float64(r.value.apparent_longitude), RightAscension: float64(r.value.right_ascension), Declination: float64(r.value.declination)}, r.code, &r.detail)
}

// GeocentricObserver calls Rust; units and errors match sky.GeocentricObserver.
func GeocentricObserver(latitude float64, heightM float64) (sky.ObserverPosition, error) {
	r := C.call_rm_sky_geocentric_observer(C.double(latitude), C.double(heightM))
	return result(sky.ObserverPosition{RhoSin: float64(r.value.rho_sin), RhoCos: float64(r.value.rho_cos)}, r.code, &r.detail)
}

// TopocentricEquatorial calls Rust; units and errors match sky.TopocentricEquatorial.
func TopocentricEquatorial(rightAscension float64, declination float64, distanceKm float64, latitude float64, heightM float64, localSiderealTime float64) (sky.Equatorial, error) {
	r := C.call_rm_sky_topocentric_equatorial(C.double(rightAscension), C.double(declination), C.double(distanceKm), C.double(latitude), C.double(heightM), C.double(localSiderealTime))
	return result(sky.Equatorial{RightAscension: float64(r.value.right_ascension), Declination: float64(r.value.declination)}, r.code, &r.detail)
}

// RefractionFromApparent calls Rust; units and errors match sky.RefractionFromApparent.
func RefractionFromApparent(altitude float64, pressureHpa float64, temperatureC float64) (float64, error) {
	return scalar(C.call_rm_sky_refraction_from_apparent(C.double(altitude), C.double(pressureHpa), C.double(temperatureC)))
}

// RefractionFromTrue calls Rust; units and errors match sky.RefractionFromTrue.
func RefractionFromTrue(altitude float64, pressureHpa float64, temperatureC float64) (float64, error) {
	return scalar(C.call_rm_sky_refraction_from_true(C.double(altitude), C.double(pressureHpa), C.double(temperatureC)))
}

// PhaseAngle calls Rust; units and errors match sky.PhaseAngle.
func PhaseAngle(elongation float64, sunDistanceKm float64, moonDistanceKm float64) (float64, error) {
	return scalar(C.call_rm_sky_phase_angle(C.double(elongation), C.double(sunDistanceKm), C.double(moonDistanceKm)))
}

// IlluminatedFraction calls Rust; units and errors match sky.IlluminatedFraction.
func IlluminatedFraction(phaseAngle float64) (float64, error) {
	return scalar(C.call_rm_sky_illuminated_fraction(C.double(phaseAngle)))
}

// BrightLimbAngle calls Rust; units and errors match sky.BrightLimbAngle.
func BrightLimbAngle(sunRightAscension float64, sunDeclination float64, moonRightAscension float64, moonDeclination float64) (float64, error) {
	return scalar(C.call_rm_sky_bright_limb_angle(C.double(sunRightAscension), C.double(sunDeclination), C.double(moonRightAscension), C.double(moonDeclination)))
}

// NewMoonIllumination calls Rust; units and errors match sky.NewMoonIllumination.
func NewMoonIllumination(jdTt float64) (sky.MoonIllumination, error) {
	r := C.call_rm_sky_moon_illumination(C.double(jdTt))
	return result(sky.MoonIllumination{Elongation: float64(r.value.elongation), PhaseAngle: float64(r.value.phase_angle), IlluminatedFraction: float64(r.value.illuminated_fraction)}, r.code, &r.detail)
}

// NextMoonQuarter calls Rust; units and errors match sky.NextMoonQuarter.
func NextMoonQuarter(jdTt float64) (sky.MoonQuarter, error) {
	r := C.call_rm_sky_next_moon_quarter(C.double(jdTt))
	return result(sky.MoonQuarter{Quarter: sky.Quarter(r.value.quarter), JdTt: float64(r.value.jd_tt)}, r.code, &r.detail)
}

// SunRiseSet calls Rust; units and errors match sky.SunRiseSet.
func SunRiseSet(jdUt1Start float64, deltaT float64, latitude float64, longitude float64) (sky.DayEvents, error) {
	r := C.call_rm_sky_sun_rise_set(C.double(jdUt1Start), C.double(deltaT), C.double(latitude), C.double(longitude))
	return result(events(r.value), r.code, &r.detail)
}

// MoonRiseSet calls Rust; units and errors match sky.MoonRiseSet.
func MoonRiseSet(jdUt1Start float64, deltaT float64, latitude float64, longitude float64) (sky.DayEvents, error) {
	r := C.call_rm_sky_moon_rise_set(C.double(jdUt1Start), C.double(deltaT), C.double(latitude), C.double(longitude))
	return result(events(r.value), r.code, &r.detail)
}

// NewTwilight calls Rust; units and errors match sky.NewTwilight.
func NewTwilight(jdUt1Start float64, deltaT float64, latitude float64, longitude float64, kind sky.Twilight) (sky.DayEvents, error) {
	r := C.call_rm_sky_twilight(C.double(jdUt1Start), C.double(deltaT), C.double(latitude), C.double(longitude), C.int32_t(kind))
	return result(events(r.value), r.code, &r.detail)
}

// JulianDay calls Rust; units and errors match sky.JulianDay.
func JulianDay(year int32, month uint32, day float64) (float64, error) {
	return scalar(C.call_rm_sky_julian_day(C.int32_t(year), C.uint32_t(month), C.double(day)))
}

// RiseTransitSet searches a UT1 day using a Go body callback receiving TT days.
// Callback errors propagate unchanged; a callback panic resumes after returning from C.
func RiseTransitSet(jdUt1Start, deltaT, latitude, longitude float64, body func(float64) (sky.BodyState, error)) (sky.DayEvents, error) {
	state := &callbackState{body: body}
	handle := cgo.NewHandle(state)
	defer handle.Delete()
	var out C.rm_sky_day_events
	var detail C.rm_sky_error_detail
	code := C.call_events(C.double(jdUt1Start), C.double(deltaT), C.double(latitude), C.double(longitude), C.uintptr_t(handle), &out, &detail)
	if state.panicked {
		panic(state.panicValue)
	}
	if state.err != nil {
		return sky.DayEvents{}, state.err
	}
	return result(events(out), code, &detail)
}
