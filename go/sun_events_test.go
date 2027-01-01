package sky

import (
	"io/fs"
	"math"
	"reflect"
	"regexp"
	"strings"
	"testing"

	"ricemath.com/sky/internal/fixture"
)

// Given values.tsv, when solar day events are replayed, then values, absences and named errors match.
func TestSunRiseSetNewTwilightReplay(t *testing.T) {
	table := must(fixture.Read("testdata/fixtures/values.tsv"))
	for _, tc := range []struct {
		name                 string
		rows, errors, absent int
	}{
		{"sun_rise_set", 117, 12, 28}, {"twilight", 327, 12, 76},
	} {
		t.Run(tc.name, func(t *testing.T) {
			r, f := replay(table, tc.name, func(v string, a []float64) (*float64, error) {
				var e DayEvents
				var err error
				if tc.name == "sun_rise_set" {
					e, err = SunRiseSet(a[0], a[1], a[2], a[3])
				} else {
					kind, field, ok := strings.Cut(v, "/")
					if !ok {
						t.Fatalf("invalid variant %q", v)
					}
					kinds := map[string]Twilight{"civil": TwilightCivil, "nautical": TwilightNautical, "astronomical": TwilightAstronomical}
					k, ok := kinds[kind]
					if !ok {
						t.Fatalf("invalid kind %q", kind)
					}
					e, err = NewTwilight(a[0], a[1], a[2], a[3], k)
					v = field
				}
				return map[string]*float64{"rise": e.Rise, "transit": e.Transit, "set": e.Set}[v], err
			})
			finish(t, f)
			t.Logf("%s: %+v", tc.name, r)
			checkPort(t, r.rows == tc.rows && r.errorRows == tc.errors && r.absentRows == tc.absent, r)
		})
	}
}

// Given seasons.tsv, when both solar longitude searches replay, then all 215 oracle and error rows pass.
func TestEquinoxSolsticeNextSolarLongitudeReplaySeasons(t *testing.T) {
	table := must(fixture.Read(repoPath(t, "tests/data/seasons.tsv")))
	rows, errorRows := 0, 0
	for _, name := range []string{"equinox_solstice", "next_solar_longitude"} {
		r, f := replay(table, name, func(_ string, a []float64) (*float64, error) {
			var y float64
			var err error
			if name == "equinox_solstice" {
				y, err = EquinoxSolstice(intArg(a[0]), uintArg(a[1]))
			} else {
				y, err = NextSolarLongitude(a[0], a[1])
			}
			return &y, err
		})
		finish(t, f)
		t.Logf("%s: %+v", name, r)
		rows += r.rows
		errorRows += r.errorRows
		checkPort(t, r.xRows == r.rows-r.errorRows, r)
	}
	checkPort(t, rows == 215 && rows-errorRows == 200 && errorRows == 15, rows, errorRows)
}

// Given years throughout the model range, when seasons are found, then seasonal gaps and year lengths stay bounded.
func TestEquinoxSolsticeSeasonalOrderAndYearLength(t *testing.T) {
	for year := int32(1001); year <= 2998; year += 101 {
		march := must(EquinoxSolstice(year, 0))
		previous := march
		for k := uint32(1); k <= 4; k++ {
			y := year
			if k == 4 {
				y++
			}
			next := must(EquinoxSolstice(y, k%4))
			checkPort(t, next-previous >= 88 && next-previous <= 95, year, k, next-previous)
			previous = next
		}
		checkPort(t, math.Abs(previous-march-365.24) <= 0.01, year, previous-march)
	}
}

// Given wrapped and exact starting longitudes, when searching, then the next crossing is later and at target; range errors propagate.
func TestNextSolarLongitudeAfterStartAndAtTarget(t *testing.T) {
	start := must(JulianDay(2024, 3, 1))
	for _, target := range []float64{0, math.Pi / 2, 2*math.Pi - 1e-9, 1e-9, -2 * math.Pi, 18 * math.Pi} {
		next := must(NextSolarLongitude(start, target))
		angle := must(NewSunPosition(next)).ApparentLongitude
		residual := diff(angle, target, "tau")
		checkPort(t, next > start && next-start < 370 && math.Abs(residual) < 1e-9, target, next, residual)
	}
	target := must(NewSunPosition(start)).ApparentLongitude
	checkPort(t, must(NextSolarLongitude(start, target))-start > 360, target)
	_, err := NextSolarLongitude(J2000-JDSpan, 0)
	checkPort(t, err == nil, err)
	_, err = NextSolarLongitude(J2000+JDSpan, 0)
	checkPort(t, errorMatches(err, "InvalidInput:jd_tt"), err)
}

func solarTestDay(month uint32, day, latitude float64) (start, deltaT, lat float64) {
	return must(JulianDay(2024, month, day)), must(DeltaT(2024)), latitude * math.Pi / 180
}

// Given the June solstice at Greenwich, when dawn and dusk are found, then twilight precedes sunrise and follows sunset.
func TestNewTwilightJuneSolsticeDawnBeforeDusk(t *testing.T) {
	start, dt, lat := solarTestDay(6, 21, 51.48)
	astronomical := must(NewTwilight(start, dt, lat, 0, TwilightAstronomical))
	nautical := must(NewTwilight(start, dt, lat, 0, TwilightNautical))
	civil := must(NewTwilight(start, dt, lat, 0, TwilightCivil))
	sun := must(SunRiseSet(start, dt, lat, 0))
	order := []*float64{nautical.Rise, civil.Rise, sun.Rise, sun.Transit, sun.Set, civil.Set}
	var previous *float64
	for i, event := range order {
		if event == nil {
			t.Fatalf("missing event %d", i)
		}
		if previous != nil {
			checkPort(t, *previous < *event, i, *event)
		}
		previous = event
	}
	if astronomical.Rise != nil {
		checkPort(t, *astronomical.Rise < *nautical.Rise, astronomical)
	}
}

// Given the equatorial equinox, when sunrise and sunset are found, then daylight is 12h7m within three minutes.
func TestSunRiseSetEquatorEquinoxDayLength(t *testing.T) {
	start, dt, lat := solarTestDay(3, 20, 0)
	sun := must(SunRiseSet(start, dt, lat, 0))
	if sun.Rise == nil || sun.Set == nil {
		t.Fatal("missing equatorial crossing")
	}
	length := *sun.Set - *sun.Rise
	checkPort(t, math.Abs(length-(12.0/24+7.0/1440)) < 3.0/1440, length)
}

// Given polar winter, when solar events are found, then sunrise and sunset are absent.
func TestSunRiseSetPolarNightHasNoSunrise(t *testing.T) {
	start, dt, lat := solarTestDay(12, 21, 78.2)
	sun := must(SunRiseSet(start, dt, lat, 0))
	checkPort(t, sun.Rise == nil && sun.Set == nil, sun)
}

// Given Greenwich on three seasonal dates, when solar transit is found, then it is within 17 minutes of noon UT1.
func TestSunRiseSetTransitNearNoonAtGreenwich(t *testing.T) {
	for _, tc := range []struct {
		month    uint32
		day, lat float64
	}{{6, 21, 51.48}, {3, 20, 0}, {12, 21, 78.2}} {
		start, dt, lat := solarTestDay(tc.month, tc.day, tc.lat)
		sun := must(SunRiseSet(start, dt, lat, 0))
		if sun.Transit == nil {
			t.Fatal("missing transit")
		}
		checkPort(t, math.Abs(*sun.Transit-(start+0.5)) < 17.0/1440, tc, *sun.Transit)
	}
}

// Given invalid arguments, when solar events run, then errors.As exposes the first invalid Rust input name.
func TestSunRiseSetNewTwilightInputOrder(t *testing.T) {
	nan := math.NaN()
	for _, tc := range []struct {
		a    [4]float64
		name string
	}{
		{[4]float64{nan, nan, nan, nan}, "jd_ut1_start"},
		{[4]float64{J2000, nan, nan, nan}, "delta_t"},
		{[4]float64{J2000, 0, nan, nan}, "latitude"},
		{[4]float64{J2000, 0, 0, nan}, "longitude"},
		{[4]float64{J2000 + JDSpan, 0, 0, 0}, "jd_tt"},
	} {
		_, sunErr := SunRiseSet(tc.a[0], tc.a[1], tc.a[2], tc.a[3])
		_, twilightErr := NewTwilight(tc.a[0], tc.a[1], tc.a[2], tc.a[3], TwilightCivil)
		for _, err := range []error{sunErr, twilightErr} {
			checkPort(t, errorMatches(err, "InvalidInput:"+tc.name), tc, err)
		}
	}
}

// Given twilight depressions, when formatted, then their names identify the selected model.
func TestTwilightString(t *testing.T) {
	for _, tc := range []struct {
		kind Twilight
		name string
	}{{TwilightCivil, "civil"}, {TwilightNautical, "nautical"}, {TwilightAstronomical, "astronomical"}, {Twilight(-1), "unknown"}, {Twilight(3), "unknown"}} {
		checkPort(t, tc.kind.String() == tc.name, tc)
	}
}

// addPendingForms reads the user-page table of Rust-only uncertainty forms and adds each name to pending.
func addPendingForms(t *testing.T, ports map[string]any, goNames, names map[string]bool, pendingGo map[string]struct{}) {
	t.Helper()
	// Rust-only uncertainty forms may be excluded by the dedicated user-page table.
	page := string(must(fs.ReadFile(repoDir(t, "docs"), "go.md")))
	_, table, found := strings.Cut(page, "## Forms with uncertainty that are not in this language yet")
	if found {
		for _, line := range strings.Split(table, "\n") {
			cells := strings.Split(line, "|")
			if len(cells) != 4 {
				continue
			}
			name := strings.Trim(strings.TrimSpace(cells[1]), "`")
			if name == "name" || strings.HasPrefix(name, "---") {
				continue
			}
			base := strings.TrimSuffix(strings.TrimSuffix(name, "_propagate"), "_u")
			_, hasPlain := ports[base]
			hasForm := goNames[strings.ToLower(strings.ReplaceAll(name, "_", ""))]
			checkPort(t, base != name && hasPlain && !hasForm && names[name], name)
			checkPort(t, strings.TrimSpace(cells[2]) != "", name)
			pendingGo[name] = struct{}{}
		}
	}
}

// Given all public Rust model modules, when their function names are extracted, then their set equals the 51 Go port entries.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"mean_obliquity": MeanObliquity, "nutation": NewNutation,
		"ecliptic_to_equatorial": EclipticToEquatorial, "equatorial_to_ecliptic": EquatorialToEcliptic,
		"equatorial_to_horizontal": EquatorialToHorizontal, "horizontal_to_equatorial": HorizontalToEquatorial,
		"parallactic_angle": ParallacticAngle, "greenwich_mean_sidereal_time": GreenwichMeanSiderealTime,
		"greenwich_apparent_sidereal_time": GreenwichApparentSiderealTime, "angular_separation": AngularSeparation,
		"precess_equatorial": PrecessEquatorial, "equatorial_to_galactic": EquatorialToGalactic, "galactic_to_equatorial": GalacticToEquatorial,
		"julian_day": JulianDay, "calendar_date": NewCalendarDate, "delta_t": DeltaT, "tt_from_ut1": TtFromUt1, "ut1_from_tt": Ut1FromTt,
		"day_of_week": DayOfWeek, "day_of_year": DayOfYear, "gregorian_easter": GregorianEaster, "jd_from_unix": JdFromUnix, "unix_from_jd": UnixFromJd,
		"sun_position": NewSunPosition, "equation_of_time": EquationOfTime, "sun_hour_angle": SunHourAngle, "sun_horizontal": SunHorizontal,
		"moon_position": NewMoonPosition, "moon_topocentric": MoonTopocentric, "moon_horizontal": MoonHorizontal,
		"geocentric_observer": GeocentricObserver, "topocentric_equatorial": TopocentricEquatorial,
		"refraction_from_apparent": RefractionFromApparent, "refraction_from_true": RefractionFromTrue, "rise_transit_set": RiseTransitSet,
		"phase_angle": PhaseAngle, "illuminated_fraction": IlluminatedFraction, "bright_limb_angle": BrightLimbAngle,
		"moon_illumination": NewMoonIllumination, "next_moon_quarter": NextMoonQuarter, "next_moon_apsis": NextMoonApsis,
		"next_moon_node": NextMoonNode, "lunar_shadow_radii": LunarShadowRadii, "next_lunar_eclipse": NextLunarEclipse, "next_solar_eclipse": NextSolarEclipse,
		"local_solar_eclipse": NewLocalSolarEclipse,
		"moon_rise_set":       MoonRiseSet, "sun_rise_set": SunRiseSet, "twilight": NewTwilight, "next_solar_longitude": NextSolarLongitude, "equinox_solstice": EquinoxSolstice,
	}
	names := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)(?:\(|<)`)
	for _, module := range []string{"frames", "illumination", "moon", "moon_events", "parallax", "phases", "refraction", "riseset", "sun", "sun_events", "time"} {
		source := string(must(fs.ReadFile(repoDir(t, "src"), module+".rs")))
		source, _, _ = strings.Cut(source, "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			names[match[1]] = true
		}
	}
	// The Go row for uncertain numbers empties pendingGo.
	pendingGo := map[string]struct{}{"julian_day_propagate": {}, "julian_day_u": {}, "moon_position_propagate": {}, "moon_position_u": {}, "sun_position_propagate": {}, "sun_position_u": {}, "next_solar_longitude_propagate": {}, "next_solar_longitude_u": {}, "moon_illumination_propagate": {}, "moon_illumination_u": {}, "lunar_shadow_radii_propagate": {}, "lunar_shadow_radii_u": {}, "next_moon_quarter_propagate": {}, "next_moon_quarter_u": {}, "next_moon_apsis_propagate": {}, "next_moon_apsis_u": {}, "next_moon_node_propagate": {}, "next_moon_node_u": {}, "next_lunar_eclipse_propagate": {}, "next_lunar_eclipse_u": {}, "next_solar_eclipse_propagate": {}, "next_solar_eclipse_u": {}}
	// Read exported Go declarations so an omission becomes stale when its form is added.
	goNames := map[string]bool{}
	goPattern := regexp.MustCompile(`(?m)^func (?:New)?([A-Z][A-Za-z0-9]*)(?:\(|\[)`)
	goDir := repoDir(t, "go")
	for _, file := range must(fs.Glob(goDir, "*.go")) {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		for _, match := range goPattern.FindAllStringSubmatch(string(must(fs.ReadFile(goDir, file))), -1) {
			goNames[strings.ToLower(match[1])] = true
		}
	}
	addPendingForms(t, ports, goNames, names, pendingGo)
	checkPort(t, len(names) == 51+len(pendingGo) && len(ports) == 51, len(names), len(ports))
	for name := range names {
		port, ok := ports[name]
		if _, pending := pendingGo[name]; pending {
			checkPort(t, !ok, name)
			continue
		}
		checkPort(t, ok && reflect.TypeOf(port).Kind() == reflect.Func, name)
	}
	for name := range pendingGo {
		checkPort(t, names[name], name)
	}
}

// Given invalid kinds and simultaneous invalid inputs, when searching, then named errors follow argument order.
func TestNewTwilightNextSolarLongitudeEquinoxSolsticeInvalidInputs(t *testing.T) {
	for _, kind := range []Twilight{-1, 3} {
		_, err := NewTwilight(J2000, 0, 0, 0, kind)
		checkPort(t, errorMatches(err, "InvalidInput:kind"), err)
		_, err = NewTwilight(math.NaN(), 0, 0, 0, kind)
		checkPort(t, errorMatches(err, "InvalidInput:jd_ut1_start"), err)
	}
	for _, tc := range []struct {
		jd, lon float64
		name    string
	}{
		{math.NaN(), math.NaN(), "jd_tt"}, {J2000, math.Inf(1), "longitude"},
	} {
		_, err := NextSolarLongitude(tc.jd, tc.lon)
		checkPort(t, errorMatches(err, "InvalidInput:"+tc.name), err)
	}
	for _, tc := range []struct {
		year int32
		k    uint32
		name string
	}{
		{-10000, 4, "year"}, {10000, 4, "year"}, {2024, 4, "k"},
	} {
		_, err := EquinoxSolstice(tc.year, tc.k)
		checkPort(t, errorMatches(err, "InvalidInput:"+tc.name), err)
	}
}
