//go:build cgo

package skycgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_sky_capi.a -ldl -lpthread -lm
#include "ricemath_sky.h"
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

// invoke owns the output and error detail for one synchronous C call.
func invoke[CValue, Value any](f func(*CValue, *C.rm_sky_error_detail) C.int32_t, convert func(CValue) Value) (Value, error) {
	var out CValue
	var detail C.rm_sky_error_detail
	code := f(&out, &detail)
	return result(convert(out), code, &detail)
}

func scalar(f func(*C.double, *C.rm_sky_error_detail) C.int32_t) (float64, error) {
	return invoke(f, func(out C.double) float64 { return float64(out) })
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
	return invoke(func(out *C.rm_sky_calendar_date_values, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_calendar_date(C.double(jd), out, detail)
	}, func(out C.rm_sky_calendar_date_values) sky.CalendarDate {
		return sky.CalendarDate{Year: int32(out.year), Month: uint32(out.month), Day: float64(out.day)}
	})
}

// DeltaT calls Rust; units and errors match sky.DeltaT.
func DeltaT(year float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_delta_t(C.double(year), out, detail)
	})
}

// TtFromUt1 calls Rust; units and errors match sky.TtFromUt1.
func TtFromUt1(jdUt1 float64, deltaT float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_tt_from_ut1(C.double(jdUt1), C.double(deltaT), out, detail)
	})
}

// Ut1FromTt calls Rust; units and errors match sky.Ut1FromTt.
func Ut1FromTt(jdTt float64, deltaT float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_ut1_from_tt(C.double(jdTt), C.double(deltaT), out, detail)
	})
}

// MeanObliquity calls Rust; units and errors match sky.MeanObliquity.
func MeanObliquity(jdTt float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_mean_obliquity(C.double(jdTt), out, detail)
	})
}

// NewNutation calls Rust; units and errors match sky.NewNutation.
func NewNutation(jdTt float64) (sky.Nutation, error) {
	return invoke(func(out *C.rm_sky_nutation_values, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_nutation(C.double(jdTt), out, detail)
	}, func(out C.rm_sky_nutation_values) sky.Nutation {
		return sky.Nutation{Longitude: float64(out.longitude), Obliquity: float64(out.obliquity)}
	})
}

// EclipticToEquatorial calls Rust; units and errors match sky.EclipticToEquatorial.
func EclipticToEquatorial(longitude float64, latitude float64, obliquity float64) (sky.Equatorial, error) {
	return invoke(func(out *C.rm_sky_equatorial, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_ecliptic_to_equatorial(C.double(longitude), C.double(latitude), C.double(obliquity), out, detail)
	}, func(out C.rm_sky_equatorial) sky.Equatorial {
		return sky.Equatorial{RightAscension: float64(out.right_ascension), Declination: float64(out.declination)}
	})
}

// EquatorialToHorizontal calls Rust; units and errors match sky.EquatorialToHorizontal.
func EquatorialToHorizontal(hourAngle float64, declination float64, latitude float64) (sky.Horizontal, error) {
	return invoke(func(out *C.rm_sky_horizontal, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_equatorial_to_horizontal(C.double(hourAngle), C.double(declination), C.double(latitude), out, detail)
	}, func(out C.rm_sky_horizontal) sky.Horizontal {
		return sky.Horizontal{Azimuth: float64(out.azimuth), Altitude: float64(out.altitude)}
	})
}

// GreenwichMeanSiderealTime calls Rust; units and errors match sky.GreenwichMeanSiderealTime.
func GreenwichMeanSiderealTime(jdUt1 float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_greenwich_mean_sidereal_time(C.double(jdUt1), out, detail)
	})
}

// GreenwichApparentSiderealTime calls Rust; units and errors match sky.GreenwichApparentSiderealTime.
func GreenwichApparentSiderealTime(jdUt1 float64, jdTt float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_greenwich_apparent_sidereal_time(C.double(jdUt1), C.double(jdTt), out, detail)
	})
}

// AngularSeparation calls Rust; units and errors match sky.AngularSeparation.
func AngularSeparation(ra1 float64, dec1 float64, ra2 float64, dec2 float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_angular_separation(C.double(ra1), C.double(dec1), C.double(ra2), C.double(dec2), out, detail)
	})
}

// NewSunPosition calls Rust; units and errors match sky.NewSunPosition.
func NewSunPosition(jdTt float64) (sky.SunPosition, error) {
	return invoke(func(out *C.rm_sky_sun_position_values, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_sun_position(C.double(jdTt), out, detail)
	}, func(out C.rm_sky_sun_position_values) sky.SunPosition {
		return sky.SunPosition{TrueLongitude: float64(out.true_longitude), ApparentLongitude: float64(out.apparent_longitude), Distance: float64(out.distance), RightAscension: float64(out.right_ascension), Declination: float64(out.declination)}
	})
}

// NewMoonPosition calls Rust; units and errors match sky.NewMoonPosition.
func NewMoonPosition(jdTt float64) (sky.MoonPosition, error) {
	return invoke(func(out *C.rm_sky_moon_position_values, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_moon_position(C.double(jdTt), out, detail)
	}, func(out C.rm_sky_moon_position_values) sky.MoonPosition {
		return sky.MoonPosition{Longitude: float64(out.longitude), Latitude: float64(out.latitude), Distance: float64(out.distance), Parallax: float64(out.parallax), ApparentLongitude: float64(out.apparent_longitude), RightAscension: float64(out.right_ascension), Declination: float64(out.declination)}
	})
}

// GeocentricObserver calls Rust; units and errors match sky.GeocentricObserver.
func GeocentricObserver(latitude float64, heightM float64) (sky.ObserverPosition, error) {
	return invoke(func(out *C.rm_sky_observer_position, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_geocentric_observer(C.double(latitude), C.double(heightM), out, detail)
	}, func(out C.rm_sky_observer_position) sky.ObserverPosition {
		return sky.ObserverPosition{RhoSin: float64(out.rho_sin), RhoCos: float64(out.rho_cos)}
	})
}

// TopocentricEquatorial calls Rust; units and errors match sky.TopocentricEquatorial.
func TopocentricEquatorial(rightAscension float64, declination float64, distanceKm float64, latitude float64, heightM float64, localSiderealTime float64) (sky.Equatorial, error) {
	return invoke(func(out *C.rm_sky_equatorial, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_topocentric_equatorial(C.double(rightAscension), C.double(declination), C.double(distanceKm), C.double(latitude), C.double(heightM), C.double(localSiderealTime), out, detail)
	}, func(out C.rm_sky_equatorial) sky.Equatorial {
		return sky.Equatorial{RightAscension: float64(out.right_ascension), Declination: float64(out.declination)}
	})
}

// RefractionFromApparent calls Rust; units and errors match sky.RefractionFromApparent.
func RefractionFromApparent(altitude float64, pressureHpa float64, temperatureC float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_refraction_from_apparent(C.double(altitude), C.double(pressureHpa), C.double(temperatureC), out, detail)
	})
}

// RefractionFromTrue calls Rust; units and errors match sky.RefractionFromTrue.
func RefractionFromTrue(altitude float64, pressureHpa float64, temperatureC float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_refraction_from_true(C.double(altitude), C.double(pressureHpa), C.double(temperatureC), out, detail)
	})
}

// PhaseAngle calls Rust; units and errors match sky.PhaseAngle.
func PhaseAngle(elongation float64, sunDistanceKm float64, moonDistanceKm float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_phase_angle(C.double(elongation), C.double(sunDistanceKm), C.double(moonDistanceKm), out, detail)
	})
}

// IlluminatedFraction calls Rust; units and errors match sky.IlluminatedFraction.
func IlluminatedFraction(phaseAngle float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_illuminated_fraction(C.double(phaseAngle), out, detail)
	})
}

// BrightLimbAngle calls Rust; units and errors match sky.BrightLimbAngle.
func BrightLimbAngle(sunRightAscension float64, sunDeclination float64, moonRightAscension float64, moonDeclination float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_bright_limb_angle(C.double(sunRightAscension), C.double(sunDeclination), C.double(moonRightAscension), C.double(moonDeclination), out, detail)
	})
}

// NewMoonIllumination calls Rust; units and errors match sky.NewMoonIllumination.
func NewMoonIllumination(jdTt float64) (sky.MoonIllumination, error) {
	return invoke(func(out *C.rm_sky_moon_illumination_values, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_moon_illumination(C.double(jdTt), out, detail)
	}, func(out C.rm_sky_moon_illumination_values) sky.MoonIllumination {
		return sky.MoonIllumination{Elongation: float64(out.elongation), PhaseAngle: float64(out.phase_angle), IlluminatedFraction: float64(out.illuminated_fraction)}
	})
}

// NextMoonQuarter calls Rust; units and errors match sky.NextMoonQuarter.
func NextMoonQuarter(jdTt float64) (sky.MoonQuarter, error) {
	return invoke(func(out *C.rm_sky_moon_quarter, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_next_moon_quarter(C.double(jdTt), out, detail)
	}, func(out C.rm_sky_moon_quarter) sky.MoonQuarter {
		return sky.MoonQuarter{Quarter: sky.Quarter(out.quarter), JdTt: float64(out.jd_tt)}
	})
}

// SunRiseSet calls Rust; units and errors match sky.SunRiseSet.
func SunRiseSet(jdUt1Start float64, deltaT float64, latitude float64, longitude float64) (sky.DayEvents, error) {
	return invoke(func(out *C.rm_sky_day_events, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_sun_rise_set(C.double(jdUt1Start), C.double(deltaT), C.double(latitude), C.double(longitude), out, detail)
	}, func(out C.rm_sky_day_events) sky.DayEvents { return events(out) })
}

// MoonRiseSet calls Rust; units and errors match sky.MoonRiseSet.
func MoonRiseSet(jdUt1Start float64, deltaT float64, latitude float64, longitude float64) (sky.DayEvents, error) {
	return invoke(func(out *C.rm_sky_day_events, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_moon_rise_set(C.double(jdUt1Start), C.double(deltaT), C.double(latitude), C.double(longitude), out, detail)
	}, func(out C.rm_sky_day_events) sky.DayEvents { return events(out) })
}

// NewTwilight calls Rust; units and errors match sky.NewTwilight.
func NewTwilight(jdUt1Start float64, deltaT float64, latitude float64, longitude float64, kind sky.Twilight) (sky.DayEvents, error) {
	return invoke(func(out *C.rm_sky_day_events, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_twilight(C.double(jdUt1Start), C.double(deltaT), C.double(latitude), C.double(longitude), C.int32_t(kind), out, detail)
	}, func(out C.rm_sky_day_events) sky.DayEvents { return events(out) })
}

// JulianDay calls Rust; units and errors match sky.JulianDay.
func JulianDay(year int32, month uint32, day float64) (float64, error) {
	return scalar(func(out *C.double, detail *C.rm_sky_error_detail) C.int32_t {
		return C.rm_sky_julian_day(C.int32_t(year), C.uint32_t(month), C.double(day), out, detail)
	})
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
