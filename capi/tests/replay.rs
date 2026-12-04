//! Replay fixtures through the exported C boundary and the Rust core.

#[cfg(test)]
mod tests {
    use core::str::FromStr;
    use ricemath_sky::{
        frames, illumination, moon, parallax, phases, refraction, sun, sun_events, time,
    };
    use ricemath_sky_capi::*;
    use std::time::Instant;

    trait Word {
        fn word(self) -> u64;
    }
    impl Word for f64 {
        fn word(self) -> u64 {
            self.to_bits()
        }
    }
    impl Word for i32 {
        fn word(self) -> u64 {
            u64::from(u32::from_ne_bytes(self.to_ne_bytes()))
        }
    }
    impl Word for u32 {
        fn word(self) -> u64 {
            u64::from(self)
        }
    }
    impl Word for ricemath_sky::Quarter {
        fn word(self) -> u64 {
            match self {
                Self::New => 0,
                Self::FirstQuarter => 1,
                Self::Full => 2,
                Self::LastQuarter => 3,
                _ => u64::MAX,
            }
        }
    }
    impl Word for bool {
        fn word(self) -> u64 {
            u64::from(self)
        }
    }
    impl Word for phases::LunarEclipseKind {
        fn word(self) -> u64 {
            match self {
                Self::Penumbral => 0,
                Self::Partial => 1,
                Self::Total => 2,
            }
        }
    }
    impl Word for phases::SolarEclipseKind {
        fn word(self) -> u64 {
            match self {
                Self::Partial => 0,
                Self::Annular => 1,
                Self::Total => 2,
            }
        }
    }
    impl Fields for (f64, f64) {
        fn fields(&self) -> Vec<(&'static str, u64)> {
            vec![("umbra", self.0.to_bits()), ("penumbra", self.1.to_bits())]
        }
    }
    impl Marker for (f64, f64) {
        fn marker() -> Self {
            (f64::marker(), f64::marker())
        }
    }
    trait Fields {
        fn fields(&self) -> Vec<(&'static str, u64)>;
    }
    trait Marker {
        fn marker() -> Self;
    }
    impl Fields for f64 {
        fn fields(&self) -> Vec<(&'static str, u64)> {
            vec![("-", self.to_bits())]
        }
    }
    impl Fields for u32 {
        fn fields(&self) -> Vec<(&'static str, u64)> {
            vec![("-", u64::from(*self))]
        }
    }
    impl Fields for (u32, u32) {
        fn fields(&self) -> Vec<(&'static str, u64)> {
            vec![("-", (u64::from(self.0) << 32) | u64::from(self.1))]
        }
    }
    impl Marker for (u32, u32) {
        fn marker() -> Self {
            (1234, 5678)
        }
    }
    impl Marker for f64 {
        fn marker() -> Self {
            f64::from_bits(0x7ff8_1234_5678_9abc)
        }
    }
    impl Marker for i32 {
        fn marker() -> Self {
            -1234
        }
    }
    impl Marker for u32 {
        fn marker() -> Self {
            1234
        }
    }
    macro_rules! fields {
        ($core:ty, $c:ty, $($field:ident),+) => {
            impl Fields for $core {
                fn fields(&self) -> Vec<(&'static str, u64)> {
                    vec![$((stringify!($field), self.$field.word())),+]
                }
            }
            impl Fields for $c {
                fn fields(&self) -> Vec<(&'static str, u64)> {
                    vec![$((stringify!($field), self.$field.word())),+]
                }
            }
            impl Marker for $c {
                fn marker() -> Self { Self { $($field: Marker::marker()),+ } }
            }
        };
    }
    fields!(
        ricemath_sky::CalendarDate,
        RmSkyCalendarDateValues,
        year,
        month,
        day
    );
    fields!(
        ricemath_sky::Nutation,
        RmSkyNutationValues,
        longitude,
        obliquity
    );
    fields!(
        ricemath_sky::Equatorial,
        RmSkyEquatorial,
        right_ascension,
        declination
    );
    fields!(ricemath_sky::Horizontal, RmSkyHorizontal, azimuth, altitude);
    fields!(
        ricemath_sky::SunPosition,
        RmSkySunPositionValues,
        true_longitude,
        apparent_longitude,
        distance,
        right_ascension,
        declination
    );
    fields!(
        ricemath_sky::MoonPosition,
        RmSkyMoonPositionValues,
        longitude,
        latitude,
        distance,
        parallax,
        apparent_longitude,
        right_ascension,
        declination
    );
    fields!(
        ricemath_sky::ObserverPosition,
        RmSkyObserverPosition,
        rho_sin,
        rho_cos
    );
    fields!(
        ricemath_sky::MoonIllumination,
        RmSkyMoonIlluminationValues,
        elongation,
        phase_angle,
        illuminated_fraction
    );
    fields!(ricemath_sky::MoonQuarter, RmSkyMoonQuarter, quarter, jd_tt);

    fields!(phases::MoonApsis, RmSkyMoonApsis, perigee, jd_tt, distance);
    fields!(phases::MoonNode, RmSkyMoonNode, ascending, jd_tt);
    fields!(
        phases::LunarEclipse,
        RmSkyLunarEclipse,
        kind,
        jd_tt,
        separation,
        umbral_magnitude,
        penumbral_magnitude
    );
    fields!(
        phases::SolarEclipse,
        RmSkySolarEclipse,
        kind,
        jd_tt,
        axis_distance
    );

    fn dirty_detail() -> RmSkyErrorDetail {
        RmSkyErrorDetail {
            code: -1,
            set: 31,
            expected: 11,
            found: 12,
            index: 13,
            expected_value: 14.0,
            found_value: 15.0,
            field: [1; 32],
            reason: [2; 128],
        }
    }
    fn same_detail(a: &RmSkyErrorDetail, b: &RmSkyErrorDetail) -> bool {
        a == b
            && a.expected_value.to_bits() == b.expected_value.to_bits()
            && a.found_value.to_bits() == b.found_value.to_bits()
    }
    fn zero_detail() -> RmSkyErrorDetail {
        RmSkyErrorDetail {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }
    fn argument<T: FromStr>(text: &str) -> T
    where
        T::Err: core::fmt::Debug,
    {
        // Match common::int/uint: fixture integers have decimal float spelling.
        let value = text
            .parse::<f64>()
            .unwrap_or_else(|e| panic!("bad argument {text}: {e}"));
        text.parse()
            .or_else(|_| value.to_string().parse())
            .unwrap_or_else(|e| panic!("bad typed argument {text}: {e:?}"))
    }

    #[derive(Debug)]
    struct Row<'a> {
        function: &'a str,
        variant: &'a str,
        args: Vec<&'a str>,
        error: &'a str,
    }
    impl Row<'_> {
        fn check<C: Fields + Marker, R: Fields>(
            &self,
            inputs: &[&str],
            result: Result<R, ricemath_sky::Error>,
            call: impl Fn(&mut C, *mut RmSkyErrorDetail) -> i32,
        ) -> Vec<&'static str> {
            assert_eq!(self.args.len(), inputs.len());
            let mut differences = Vec::new();
            let mut out = C::marker();
            let marker = out.fields();
            let mut detail = dirty_detail();
            let code = call(&mut out, &raw mut detail);
            match result {
                Ok(value) => {
                    if self.error != "-" {
                        differences.push("expected fixture error");
                    }
                    if code != 0 {
                        differences.push("success code");
                    }
                    let want = value.fields();
                    let got = out.fields();
                    let expected = want.iter().find(|(name, _)| *name == self.variant);
                    let actual = got.iter().find(|(name, _)| *name == self.variant);
                    if expected.is_none() || expected != actual {
                        differences.push("value bits");
                    }
                    if !same_detail(&detail, &zero_detail()) {
                        differences.push("success detail");
                    }
                }
                Err(error) => {
                    let expected_code = error_code(&error, inputs);
                    if self.error == "-" {
                        differences.push("unexpected core error");
                    }
                    if code != expected_code {
                        differences.push("error code");
                    }
                    if out.fields() != marker {
                        differences.push("error output marker");
                    }
                    if !same_detail(&detail, &fault_of(&error, inputs).detail()) {
                        differences.push("error detail");
                    }
                    let mut retry = C::marker();
                    if call(&mut retry, core::ptr::null_mut()) != expected_code {
                        differences.push("null detail error code");
                    }
                    if retry.fields() != marker {
                        differences.push("null detail output marker");
                    }
                }
            }
            if let Some(name) = self.error.strip_prefix("InvalidInput:") {
                let expected = inputs
                    .iter()
                    .position(|input| *input == name)
                    .and_then(|k| i32::try_from(k).ok())
                    .map(|k| 1 + 256 * (k + 1));
                if expected.unwrap_or(RM_SKY_INVALID_INPUT) != code {
                    differences.push("fixture input position");
                }
            }
            differences
        }
    }

    fn replay_row(row: &Row<'_>) -> (Vec<&'static str>, (usize, usize)) {
        if row.function == "gregorian_easter" {
            let year = argument(row.args.first().unwrap());
            let differences = row.check::<(u32, u32), _>(
                &["year"],
                time::gregorian_easter(year),
                |out, detail| {
                    // SAFETY: tuple fields and detail are separate aligned writable locals.
                    unsafe { rm_sky_gregorian_easter(year, &raw mut out.0, &raw mut out.1, detail) }
                },
            );
            return (differences, (0, 0));
        }
        if row.function == "lunar_shadow_radii" {
            let jd_tt = argument(row.args.first().unwrap());
            let differences = row.check::<(f64, f64), _>(
                &["jd_tt"],
                phases::lunar_shadow_radii(jd_tt),
                |out, detail| {
                    // SAFETY: tuple fields and detail are separate aligned writable locals.
                    unsafe {
                        rm_sky_lunar_shadow_radii(jd_tt, &raw mut out.0, &raw mut out.1, detail)
                    }
                },
            );
            return (differences, (0, 0));
        }
        // The table binds argument names once for core, C, and error positions.
        macro_rules! replay {
            ($($module:ident :: $function:ident, $c:ident, $out:ty, ($($arg:ident: $ty:ty),*), $rows:literal, $errors:literal;)+) => {{
                match row.function {
                    $(stringify!($function) => {
                        let mut values = row.args.iter();
                        $(let $arg: $ty = argument(values.next().unwrap_or_else(|| panic!("missing argument")));)*
                        let inputs = [$(stringify!($arg)),*];
                        let result = $module::$function($($arg),*);
                        let differences = row.check::<$out, _>(&inputs, result, |out, detail| {
                            // SAFETY: out and detail are separate aligned, writable locals; detail may be null.
                            unsafe { $c($($arg),*, out, detail) }
                        });
                        (differences, ($rows, $errors))
                    },)+
                    other => panic!("unexpected non-event function {other}"),
                }
            }};
        }
        replay! {
            sun::sun_horizontal, rm_sky_sun_horizontal, RmSkyHorizontal, (jd_ut1: f64, delta_t: f64, latitude: f64, longitude: f64), 0, 0;
            phases::next_moon_apsis, rm_sky_next_moon_apsis, RmSkyMoonApsis, (jd_tt: f64), 0, 0;
            phases::next_moon_node, rm_sky_next_moon_node, RmSkyMoonNode, (jd_tt: f64), 0, 0;
            phases::next_lunar_eclipse, rm_sky_next_lunar_eclipse, RmSkyLunarEclipse, (jd_tt: f64), 0, 0;
            phases::next_solar_eclipse, rm_sky_next_solar_eclipse, RmSkySolarEclipse, (jd_tt: f64), 0, 0;
            sun_events::next_solar_longitude, rm_sky_next_solar_longitude, f64, (jd_tt: f64, longitude: f64), 0, 0;
            sun_events::equinox_solstice, rm_sky_equinox_solstice, f64, (year: i32, k: u32), 0, 0;
            time::day_of_week, rm_sky_day_of_week, u32, (jd: f64), 0, 0;
            time::day_of_year, rm_sky_day_of_year, u32, (year: i32, month: u32, day: u32), 0, 0;
            time::jd_from_unix, rm_sky_jd_from_unix, f64, (seconds: f64), 0, 0;
            time::unix_from_jd, rm_sky_unix_from_jd, f64, (jd: f64), 0, 0;
            moon::moon_topocentric, rm_sky_moon_topocentric, RmSkyEquatorial, (jd_ut1: f64, delta_t: f64, latitude: f64, longitude: f64, height_m: f64), 0, 0;
            moon::moon_horizontal, rm_sky_moon_horizontal, RmSkyHorizontal, (jd_ut1: f64, delta_t: f64, latitude: f64, longitude: f64, height_m: f64), 0, 0;
            sun::equation_of_time, rm_sky_equation_of_time, f64, (jd_tt: f64), 0, 0;
            sun::sun_hour_angle, rm_sky_sun_hour_angle, f64, (jd_ut1: f64, delta_t: f64, longitude: f64), 0, 0;
            time::julian_day, rm_sky_julian_day, f64, (year: i32, month: u32, day: f64), 68, 10;
            time::calendar_date, rm_sky_calendar_date, RmSkyCalendarDateValues, (jd: f64), 303, 12;
            time::delta_t, rm_sky_delta_t, f64, (year: f64), 32, 4;
            time::tt_from_ut1, rm_sky_tt_from_ut1, f64, (jd_ut1: f64, delta_t: f64), 10, 4;
            time::ut1_from_tt, rm_sky_ut1_from_tt, f64, (jd_tt: f64, delta_t: f64), 10, 4;
            frames::mean_obliquity, rm_sky_mean_obliquity, f64, (jd_tt: f64), 32, 4;
            frames::nutation, rm_sky_nutation, RmSkyNutationValues, (jd_tt: f64), 64, 8;
            frames::ecliptic_to_equatorial, rm_sky_ecliptic_to_equatorial, RmSkyEquatorial, (longitude: f64, latitude: f64, obliquity: f64), 332, 12;
            frames::equatorial_to_horizontal, rm_sky_equatorial_to_horizontal, RmSkyHorizontal, (hour_angle: f64, declination: f64, latitude: f64), 564, 12;
            frames::greenwich_mean_sidereal_time, rm_sky_greenwich_mean_sidereal_time, f64, (jd_ut1: f64), 42, 4;
            frames::greenwich_apparent_sidereal_time, rm_sky_greenwich_apparent_sidereal_time, f64, (jd_ut1: f64, jd_tt: f64), 44, 6;
            frames::angular_separation, rm_sky_angular_separation, f64, (ra1: f64, dec1: f64, ra2: f64, dec2: f64), 33, 4;
            sun::sun_position, rm_sky_sun_position, RmSkySunPositionValues, (jd_tt: f64), 220, 20;
            moon::moon_position, rm_sky_moon_position, RmSkyMoonPositionValues, (jd_tt: f64), 308, 28;
            parallax::geocentric_observer, rm_sky_geocentric_observer, RmSkyObserverPosition, (latitude: f64, height_m: f64), 90, 10;
            parallax::topocentric_equatorial, rm_sky_topocentric_equatorial, RmSkyEquatorial, (right_ascension: f64, declination: f64, distance_km: f64, latitude: f64, height_m: f64, local_sidereal_time: f64), 254, 14;
            refraction::refraction_from_apparent, rm_sky_refraction_from_apparent, f64, (altitude: f64, pressure_hpa: f64, temperature_c: f64), 67, 7;
            refraction::refraction_from_true, rm_sky_refraction_from_true, f64, (altitude: f64, pressure_hpa: f64, temperature_c: f64), 67, 7;
            illumination::phase_angle, rm_sky_phase_angle, f64, (elongation: f64, sun_distance_km: f64, moon_distance_km: f64), 35, 5;
            illumination::illuminated_fraction, rm_sky_illuminated_fraction, f64, (phase_angle: f64), 14, 3;
            illumination::bright_limb_angle, rm_sky_bright_limb_angle, f64, (sun_right_ascension: f64, sun_declination: f64, moon_right_ascension: f64, moon_declination: f64), 24, 4;
            phases::moon_illumination, rm_sky_moon_illumination, RmSkyMoonIlluminationValues, (jd_tt: f64), 123, 12;
            phases::next_moon_quarter, rm_sky_next_moon_quarter, RmSkyMoonQuarter, (jd_tt: f64), 64, 8;
        }
    }

    #[test]
    fn replay_positions_and_frames() {
        let started = Instant::now();
        let mut lines = include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let column = |name: &str| columns.iter().position(|c| *c == name).unwrap();
        let args = ["a1", "a2", "a3", "a4", "a5", "a6", "a7"].map(column);
        let mut counts = std::collections::BTreeMap::new();
        let mut failures = Vec::new();
        for line in lines {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), columns.len());
            let row = Row {
                function: cells[column("function")],
                variant: cells[column("variant")],
                args: args
                    .iter()
                    .map(|i| cells[*i])
                    .filter(|s| *s != "-")
                    .collect(),
                error: cells[column("error")],
            };
            if matches!(
                row.function,
                "rise_transit_set" | "sun_rise_set" | "twilight" | "moon_rise_set"
            ) {
                continue;
            }
            let (differences, (want_rows, want_errors)) = replay_row(&row);
            let count = counts
                .entry(row.function)
                .or_insert((0, 0, want_rows, want_errors));
            count.0 += 1;
            count.1 += usize::from(row.error != "-");
            if !differences.is_empty() {
                failures.push(format!(
                    "{} variant={} args={:?}: {}",
                    row.function,
                    row.variant,
                    row.args,
                    differences.join(", ")
                ));
            }
        }
        assert_eq!(counts.len(), 23);
        let mut total = (0, 0);
        for (function, (rows, errors, want_rows, want_errors)) in counts {
            println!("{function}: {rows} rows / {errors} error rows");
            assert_eq!((rows, errors), (want_rows, want_errors), "{function}");
            total.0 += rows;
            total.1 += errors;
        }
        println!(
            "{} replayed rows / {} error rows in {:.6} seconds",
            total.0,
            total.1,
            started.elapsed().as_secs_f64()
        );
        assert_eq!(total, (2800, 202));
        assert!(
            failures.is_empty(),
            "{} differing rows:\n{}",
            failures.len(),
            failures
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        );
    }

    #[test]
    fn replay_calendar_moon_and_sun_exports() {
        let mut counts = std::collections::BTreeMap::new();
        let mut skipped = 0;
        for (data, kind) in [
            (include_str!("../../tests/data/calendar.tsv"), 0),
            (include_str!("../../tests/data/moon_local.tsv"), 1),
            (include_str!("../../tests/data/sun_local.tsv"), 2),
            (include_str!("../../tests/data/moon_apsides.tsv"), 2),
            (include_str!("../../tests/data/lunar_eclipse.tsv"), 2),
            (include_str!("../../tests/data/solar_eclipse.tsv"), 2),
            (include_str!("../../tests/data/seasons.tsv"), 2),
        ] {
            for line in data
                .lines()
                .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
            {
                let c: Vec<_> = line.split('\t').collect();
                let function = *c.first().unwrap();
                if !matches!(
                    function,
                    "day_of_week"
                        | "day_of_year"
                        | "gregorian_easter"
                        | "jd_from_unix"
                        | "unix_from_jd"
                        | "moon_topocentric"
                        | "moon_horizontal"
                        | "equation_of_time"
                        | "sun_hour_angle"
                        | "sun_horizontal"
                        | "next_moon_apsis"
                        | "next_moon_node"
                        | "lunar_shadow_radii"
                        | "next_lunar_eclipse"
                        | "next_solar_eclipse"
                        | "next_solar_longitude"
                        | "equinox_solstice"
                ) {
                    skipped += 1;
                    continue;
                }
                let (variant, args, error) = match kind {
                    0 => ("-", c.get(1..4).unwrap(), *c.get(4).unwrap()),
                    1 => (*c.get(1).unwrap(), c.get(2..7).unwrap(), *c.get(7).unwrap()),
                    _ => (*c.get(1).unwrap(), c.get(2..9).unwrap(), *c.get(9).unwrap()),
                };
                let error = if error != "-" && !error.starts_with("InvalidInput:") {
                    format!("InvalidInput:{error}")
                } else {
                    error.to_owned()
                };
                let row = Row {
                    function,
                    variant: if matches!(function, "equation_of_time" | "sun_hour_angle") {
                        "-"
                    } else {
                        variant
                    },
                    args: args.iter().copied().filter(|v| *v != "-").collect(),
                    error: &error,
                };
                let (differences, _) = replay_row(&row);
                assert!(differences.is_empty(), "{line}: {differences:?}");
                *counts.entry(function).or_insert(0_usize) += 1;
            }
        }
        assert_eq!(counts.len(), 17);
        println!("new exports: {counts:?}; {skipped} rows without these exports skipped");
    }

    macro_rules! event_fields {
        ($($field:ident),+) => {
            impl Fields for RmSkyDayEvents {
                fn fields(&self) -> Vec<(&'static str, u64)> { vec![$((stringify!($field), self.$field.word())),+] }
            }
            impl Marker for RmSkyDayEvents {
                fn marker() -> Self { Self { $($field: Marker::marker()),+ } }
            }
        };
    }
    event_fields! { rise, transit, set, has_rise, has_transit, has_set }
    unsafe extern "C" fn body(
        ctx: *mut core::ffi::c_void,
        _: f64,
        out: *mut RmSkyBodyState,
    ) -> i32 {
        // SAFETY: callers pass a live body state as ctx.
        let state = unsafe { ctx.cast::<RmSkyBodyState>().read() };
        // SAFETY: the library supplies an aligned, writable state.
        unsafe { out.write(state) };
        0
    }
    unsafe extern "C" fn failing_body(
        _: *mut core::ffi::c_void,
        _: f64,
        _: *mut RmSkyBodyState,
    ) -> i32 {
        1
    }
    fn check_event(
        r: &[&str],
        inputs: &[&str],
        result: Result<ricemath_sky::DayEvents, ricemath_sky::Error>,
        call: impl Fn(*mut RmSkyDayEvents, *mut RmSkyErrorDetail) -> i32,
    ) {
        let mut out = RmSkyDayEvents::marker();
        let mut detail = dirty_detail();
        let code = call(&raw mut out, &raw mut detail);
        match result {
            Ok(events) => {
                assert_eq!(code, 0, "{r:?}");
                assert!(same_detail(&detail, &zero_detail()), "{r:?}");
                let (want, has, got) = match r[1].rsplit('/').next().unwrap() {
                    "rise" => (events.rise, out.has_rise, out.rise),
                    "transit" => (events.transit, out.has_transit, out.transit),
                    "set" => (events.set, out.has_set, out.set),
                    _ => panic!("unknown event {r:?}"),
                };
                assert_eq!(has, i32::from(want.is_some()), "{r:?}");
                if let Some(value) = want {
                    assert_eq!(r[9], "-", "{r:?}");
                    assert_eq!(got.to_bits(), value.to_bits(), "{r:?}");
                } else {
                    assert_eq!(r[9], "Absent", "{r:?}");
                    assert!(got.is_nan(), "{r:?}");
                }
            }
            Err(e) => {
                assert_eq!(code, error_code(&e, inputs), "{r:?}");
                assert!(
                    same_detail(&detail, &fault_of(&e, inputs).detail()),
                    "{r:?}"
                );
                assert_eq!(out.fields(), RmSkyDayEvents::marker().fields(), "{r:?}");
                let mut retry = RmSkyDayEvents::marker();
                assert_eq!(call(&raw mut retry, core::ptr::null_mut()), code, "{r:?}");
                assert_eq!(retry.fields(), RmSkyDayEvents::marker().fields(), "{r:?}");
                if let Some(name) = r[9].strip_prefix("InvalidInput:") {
                    let position =
                        i32::try_from(inputs.iter().position(|n| *n == name).unwrap()).unwrap();
                    assert_eq!(code, 1 + 256 * (position + 1), "{r:?}");
                } else {
                    assert_eq!(r[9], "NoValue", "{r:?}");
                }
            }
        }
    }
    fn event_row(r: &[&str]) {
        use ricemath_sky::{
            moon_rise_set, rise_transit_set, sun_rise_set, twilight as core_twilight,
        };
        let a: Vec<f64> = r[2..9]
            .iter()
            .map(|s| if *s == "-" { 0.0 } else { argument(s) })
            .collect();
        let mut state = RmSkyBodyState {
            right_ascension: a[4],
            declination: a[5],
            standard_altitude: a[6],
        };
        let (kind, twilight) = match r[1].split('/').next().unwrap() {
            "civil" => (0, ricemath_sky::Twilight::Civil),
            "nautical" => (1, ricemath_sky::Twilight::Nautical),
            "astronomical" => (2, ricemath_sky::Twilight::Astronomical),
            _ if r[0] != "twilight" => (0, ricemath_sky::Twilight::Civil),
            _ => panic!("unknown twilight {r:?}"),
        };
        let ctx = (&raw mut state).cast();
        macro_rules! event {
            ($core:expr => $f:ident($($arg:expr),*) ; $($name:literal),*) => {{
                check_event(r, &[$($name),*], $core, |out, detail| {
                    // SAFETY: outputs are separate writable locals; ctx is this row's live state.
                    unsafe { $f($($arg,)* out, detail) }
                });
            }};
        }
        match r[0] {
            "rise_transit_set" => {
                event! { rise_transit_set(a[0], a[1], a[2], a[3], |_| Ok(state.into())) => rm_sky_rise_transit_set(a[0], a[1], a[2], a[3], Some(body), ctx); "jd_ut1_start", "delta_t", "latitude", "longitude", "body", "ctx" }
            }
            "sun_rise_set" => {
                event! { sun_rise_set(a[0], a[1], a[2], a[3]) => rm_sky_sun_rise_set(a[0], a[1], a[2], a[3]); "jd_ut1_start", "delta_t", "latitude", "longitude" }
            }
            "twilight" => {
                event! { core_twilight(a[0], a[1], a[2], a[3], twilight) => rm_sky_twilight(a[0], a[1], a[2], a[3], kind); "jd_ut1_start", "delta_t", "latitude", "longitude", "kind" }
            }
            "moon_rise_set" => {
                event! { moon_rise_set(a[0], a[1], a[2], a[3]) => rm_sky_moon_rise_set(a[0], a[1], a[2], a[3]); "jd_ut1_start", "delta_t", "latitude", "longitude" }
            }
            _ => panic!("unexpected event {r:?}"),
        }
    }
    #[test]
    fn replay_events() {
        let started = Instant::now();
        let functions: Vec<_> = "rise_transit_set sun_rise_set twilight moon_rise_set"
            .split(' ')
            .collect();
        let mut counts = [(0, 0, 0); 4];
        let mut no_value = 0;
        let mut all_rows = 0;
        for line in include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .skip(1)
        {
            all_rows += 1;
            let r: Vec<_> = line.split('\t').collect();
            let Some(index) = functions.iter().position(|f| *f == r[0]) else {
                continue;
            };
            event_row(&r);
            counts[index].0 += 1;
            counts[index].1 += usize::from(r[9] != "-" && r[9] != "Absent");
            counts[index].2 += usize::from(r[9] == "Absent");
            no_value += usize::from(index == 0 && r[9] == "NoValue");
        }
        assert_eq!(
            counts,
            [(96, 24, 20), (117, 12, 28), (327, 12, 76), (144, 12, 16)]
        );
        assert_eq!(no_value, 3);
        let total = counts
            .iter()
            .fold((0, 0, 0), |t, c| (t.0 + c.0, t.1 + c.1, t.2 + c.2));
        assert_eq!(total, (684, 60, 140));
        assert_eq!(all_rows, 3484);
        assert_eq!(2800 + total.0, all_rows);
        println!(
            "events: {} rows / {} error rows / {} absent rows in {:.6} seconds",
            total.0,
            total.1,
            total.2,
            started.elapsed().as_secs_f64()
        );
    }
    fn check_bad<C: Fields + Marker>(
        code: i32,
        field: &str,
        reason: &str,
        call: impl Fn(*mut C, *mut RmSkyErrorDetail) -> i32,
    ) {
        for null_detail in [false, true] {
            let mut out = C::marker();
            let mut detail = dirty_detail();
            let d = if null_detail {
                core::ptr::null_mut()
            } else {
                &raw mut detail
            };
            assert_eq!(call(&raw mut out, d), code, "{field}");
            assert_eq!(out.fields(), C::marker().fields(), "{field}");
            if !null_detail {
                let mut expected = zero_detail();
                expected.code = code;
                for (dst, src) in expected.field.iter_mut().zip(field.bytes()) {
                    *dst = core::ffi::c_char::try_from(src).unwrap();
                }
                for (dst, src) in expected.reason.iter_mut().zip(reason.bytes()) {
                    *dst = core::ffi::c_char::try_from(src).unwrap();
                }
                if reason.is_empty() {
                    detail.reason = [0; 128];
                }
                assert!(same_detail(&detail, &expected), "{detail:?}");
            }
        }
    }
    #[test]
    fn input_checks() {
        macro_rules! bad {
            ($ty:ty => $f:ident($($a:expr),*) => $code:expr, $field:expr, $reason:expr) => {{
                check_bad::<$ty>($code, $field, $reason, |out, detail| {
                    // SAFETY: output and optional detail are separate writable locals; callbacks obey their contracts.
                    unsafe { $f($($a,)* out, detail) }
                });
            }};
        }
        for jd in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            2_451_545.0 + 365_251.0,
            2_451_545.0 - 365_251.0,
        ] {
            bad! { f64 => rm_sky_mean_obliquity(jd) => 257, "jd_tt", "" }
            bad! { RmSkyNutationValues => rm_sky_nutation(jd) => 257, "jd_tt", "" }
            bad! { RmSkySunPositionValues => rm_sky_sun_position(jd) => 257, "jd_tt", "" }
            bad! { RmSkyMoonPositionValues => rm_sky_moon_position(jd) => 257, "jd_tt", "" }
            bad! { RmSkyMoonIlluminationValues => rm_sky_moon_illumination(jd) => 257, "jd_tt", "" }
            bad! { RmSkyMoonQuarter => rm_sky_next_moon_quarter(jd) => 257, "jd_tt", "" }
        }
        bad! { f64 => rm_sky_julian_day(10000, 1, 1.0) => 257, "year", "" }
        bad! { f64 => rm_sky_julian_day(2000, 0, 1.0) => 513, "month", "" }
        bad! { f64 => rm_sky_julian_day(2000, 1, f64::NAN) => 769, "day", "" }
        let jd = 2_451_545.0;
        let mut state = RmSkyBodyState {
            right_ascension: 0.0,
            declination: 0.0,
            standard_altitude: 0.0,
        };
        let ctx = (&raw mut state).cast();
        for (lat, lon, code, field) in [(2.0, 0.0, 769, "latitude"), (0.0, 7.0, 1025, "longitude")]
        {
            bad! { RmSkyDayEvents => rm_sky_sun_rise_set(jd, 0.0, lat, lon) => code, field, "" }
            bad! { RmSkyDayEvents => rm_sky_moon_rise_set(jd, 0.0, lat, lon) => code, field, "" }
            bad! { RmSkyDayEvents => rm_sky_twilight(jd, 0.0, lat, lon, 0) => code, field, "" }
            bad! { RmSkyDayEvents => rm_sky_rise_transit_set(jd, 0.0, lat, lon, Some(body), ctx) => code, field, "" }
        }
        for kind in [-1, 3] {
            bad! { RmSkyDayEvents => rm_sky_twilight(jd, 0.0, 0.0, 0.0, kind) => 1281, "kind", "the code is not 0, 1 or 2" }
        }
        bad! { RmSkyDayEvents => rm_sky_rise_transit_set(jd, 0.0, 0.0, 0.0, None, ctx) => 1284, "body", "the pointer is null" }
        bad! { RmSkyDayEvents => rm_sky_rise_transit_set(jd, 0.0, 0.0, 0.0, Some(failing_body), ctx) => 1281, "body", "the body callback returned a nonzero code" }
        state.declination = f64::NAN;
        let ctx = (&raw mut state).cast();
        bad! { RmSkyDayEvents => rm_sky_rise_transit_set(jd, 0.0, 0.0, 0.0, Some(body), ctx) => 2, "", "the body state must be finite and the declination at most pi/2 in magnitude" }
    }
}
