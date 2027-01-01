package sky

import "math"

// DayKind describes whether the Sun crosses the horizon in the clock day.
type DayKind int

const (
	// Normal means at least one sunrise or sunset occurs.
	Normal DayKind = iota
	// PolarDay means the Sun stays above the standard horizon.
	PolarDay
	// PolarNight means the Sun stays below the standard horizon.
	PolarNight
)

// SunTimesValues holds local clock hours; absent events are nil.
// DayLength is in hours, DeltaT in seconds, and Kind classifies the day.
type SunTimesValues struct {
	Sunrise, Noon, Sunset              *float64
	CivilDawn, CivilDusk               *float64
	NauticalDawn, NauticalDusk         *float64
	AstronomicalDawn, AstronomicalDusk *float64
	DayLength                          float64
	Kind                               DayKind
	DeltaT                             float64
}

// SunTimes returns sunrise, noon, sunset and three twilights for a calendar date.
// Offset includes summer time, in [-14,14] hours; latitude and longitude are
// degrees north and east, in [-90,90] and [-180,180]. UTC approximates UT1.
// Calendar errors precede offset, latitude and longitude errors. Model errors
// propagate. Missing events are nil. The flat horizon uses normal refraction.
// Example: times, err := SunTimes(2026, 6, 21, 1, 51.5, -0.1).
func SunTimes(year int32, month, day uint32, utcOffsetHours, latitudeDeg, longitudeDeg float64) (SunTimesValues, error) {
	jd, err := JulianDay(year, month, float64(day))
	if err != nil {
		return SunTimesValues{}, err
	}
	for _, c := range []struct {
		name         string
		value, limit float64
	}{{"utc_offset_hours", utcOffsetHours, 14}, {"latitude_deg", latitudeDeg, 90}, {"longitude_deg", longitudeDeg, 180}} {
		if err := inputCheck(c.name, math.Abs(c.value) <= c.limit, "must be finite and within its range"); err != nil {
			return SunTimesValues{}, err
		}
	}
	dt, err := DeltaT(float64(year) + (float64(month)-0.5)/12)
	if err != nil {
		return SunTimesValues{}, err
	}
	start := jd - utcOffsetHours/24
	lat, lon := latitudeDeg*(float64(math.Pi)/180), longitudeDeg*(float64(math.Pi)/180)
	main, err := SunRiseSet(start, dt, lat, lon)
	if err != nil {
		return SunTimesValues{}, err
	}
	var tw [3]DayEvents
	for i := range tw {
		tw[i], err = NewTwilight(start, dt, lat, lon, Twilight(i))
		if err != nil {
			return SunTimesValues{}, err
		}
	}
	hour := func(event *float64) *float64 {
		if event == nil {
			return nil
		}
		v := (*event - start) * 24
		return &v
	}
	out := SunTimesValues{Sunrise: hour(main.Rise), Noon: hour(main.Transit), Sunset: hour(main.Set), CivilDawn: hour(tw[0].Rise), CivilDusk: hour(tw[0].Set), NauticalDawn: hour(tw[1].Rise), NauticalDusk: hour(tw[1].Set), AstronomicalDawn: hour(tw[2].Rise), AstronomicalDusk: hour(tw[2].Set), DeltaT: dt}
	return sunTimesDayPart(out, start, lat)
}

func sunTimesDayPart(out SunTimesValues, start, lat float64) (SunTimesValues, error) {
	switch {
	case out.Sunrise != nil && out.Sunset != nil:
		if *out.Sunset > *out.Sunrise {
			out.DayLength = *out.Sunset - *out.Sunrise
		} else {
			out.DayLength = *out.Sunset + (24 - *out.Sunrise)
		}
	case out.Sunrise != nil:
		out.DayLength = 24 - *out.Sunrise
	case out.Sunset != nil:
		out.DayLength = *out.Sunset
	default:
		noon := 12.0
		if out.Noon != nil {
			noon = *out.Noon
		}
		sun, e := NewSunPosition(start + noon/24 + out.DeltaT/86400)
		if e != nil {
			return SunTimesValues{}, e
		}
		if float64(math.Pi)/2-math.Abs(lat-sun.Declination) > SunRiseSetAltitude {
			out.Kind = PolarDay
			out.DayLength = 24
		} else {
			out.Kind = PolarNight
		}
	}
	return out, nil
}
