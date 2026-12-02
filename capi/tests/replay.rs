//! Replay non-event fixtures through the exported C boundary and the Rust core.

#[cfg(test)]
mod tests {
    use core::str::FromStr;
    use ricemath_sky::{frames, illumination, moon, parallax, phases, refraction, sun, time};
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
                if expected != Some(code) {
                    differences.push("fixture input position");
                }
            }
            differences
        }
    }

    fn replay_row(row: &Row<'_>) -> (Vec<&'static str>, (usize, usize)) {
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
}
