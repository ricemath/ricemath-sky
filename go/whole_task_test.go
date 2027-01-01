package sky

import (
	"encoding/csv"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// Given generated clock-day rows, when SunTimes runs, then events match each row's tolerance.
func TestSunTimesReplay(t *testing.T) {
	f, err := os.Open(repoPath(t, "tests/data/whole_task.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if err := f.Close(); err != nil {
			t.Error(err)
		}
	}()
	r := csv.NewReader(f)
	r.Comma = '\t'
	r.Comment = '#'
	rows, err := r.ReadAll()
	if err != nil {
		t.Fatal(err)
	}
	checked := 0
	for _, row := range rows[1:] {
		a := make([]float64, 6)
		for i := range a {
			a[i], err = strconv.ParseFloat(row[i+2], 64)
			if err != nil {
				t.Fatal(err)
			}
		}
		got, err := SunTimes(int32(a[0]), uint32(a[1]), uint32(a[2]), a[3], a[4], a[5])
		if err != nil {
			t.Fatal(err)
		}
		fields := map[string]*float64{"sunrise": got.Sunrise, "noon": got.Noon, "sunset": got.Sunset, "civil_dawn": got.CivilDawn, "civil_dusk": got.CivilDusk, "nautical_dawn": got.NauticalDawn, "nautical_dusk": got.NauticalDusk, "astronomical_dawn": got.AstronomicalDawn, "astronomical_dusk": got.AstronomicalDusk}
		v := fields[row[1]]
		if row[8] == "-" {
			if v != nil {
				t.Fatalf("%v: expected absent", row)
			}
		} else {
			want, e := strconv.ParseFloat(row[8], 64)
			if e != nil {
				t.Fatal(e)
			}
			tol, e := strconv.ParseFloat(row[9], 64)
			if e != nil {
				t.Fatal(e)
			}
			if v == nil || math.IsNaN(*v) || math.Abs(*v-want) > tol {
				t.Fatalf("%v: got %v", row, v)
			}
		}
		checked++
	}
	if checked != 45 {
		t.Fatalf("replayed %d rows", checked)
	}
}

// Given polar days and invalid inputs, when called, then kind, length and error fields agree.
func TestSunTimesEdges(t *testing.T) {
	for _, c := range []struct {
		month uint32
		kind  DayKind
		hours float64
	}{{6, PolarDay, 24}, {12, PolarNight, 0}} {
		got, err := SunTimes(2026, c.month, 21, 1, 69.65, 18.96)
		if err != nil || got.Kind != c.kind || got.DayLength != c.hours || got.Sunrise != nil || got.Sunset != nil {
			t.Fatalf("%+v %v", got, err)
		}
	}
	for _, c := range []struct {
		day              uint32
		offset, lat, lon float64
		field            string
	}{{0, 0, 0, 0, "day"}, {21, 15, 0, 0, "utc_offset_hours"}, {21, 0, 91, 0, "latitude_deg"}, {21, 0, 0, 181, "longitude_deg"}, {21, math.NaN(), 0, 0, "utc_offset_hours"}} {
		_, err := SunTimes(2026, 6, c.day, c.offset, c.lat, c.lon)
		var input *InvalidInputError
		if !errors.As(err, &input) || !strings.EqualFold(input.Name, c.field) {
			t.Fatalf("%s: %v", c.field, err)
		}
	}
}
