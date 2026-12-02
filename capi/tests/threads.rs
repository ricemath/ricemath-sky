//! Concurrent fixture calls use independent outputs, error details, and callback contexts.

#[cfg(test)]
mod tests {
    use ricemath_sky_capi::*;

    #[derive(Debug)]
    struct Row<'a> {
        function: &'a str,
        args: Vec<&'a str>,
        error: &'a str,
    }
    unsafe extern "C" fn body(
        ctx: *mut core::ffi::c_void,
        _: f64,
        out: *mut RmSkyBodyState,
    ) -> i32 {
        // SAFETY: each call supplies its own live state as ctx.
        let state = unsafe { ctx.cast::<RmSkyBodyState>().read() };
        // SAFETY: the library provides an aligned writable output.
        unsafe { out.write(state) };
        0
    }
    fn call(row: &Row<'_>) -> (i32, Vec<u64>, RmSkyErrorDetail) {
        let a: Vec<f64> = row
            .args
            .iter()
            .map(|s| if *s == "-" { 0.0 } else { s.parse().unwrap() })
            .collect();
        let mut detail = RmSkyErrorDetail {
            code: -1,
            set: 31,
            expected: 11,
            found: 12,
            index: 13,
            expected_value: 14.0,
            found_value: 15.0,
            field: [1; 32],
            reason: [2; 128],
        };
        let mut state = RmSkyBodyState {
            right_ascension: a[4],
            declination: a[5],
            standard_altitude: a[6],
        };
        let mark = f64::from_bits(0x7ff8_1234_5678_9abc);
        let mut scalar = mark;
        let ctx = (&raw mut state).cast();
        macro_rules! invoke {
            ($ty:ident { $($field:ident),+ } => $f:ident($($arg:expr),*)) => {{
                let mut out = $ty { $($field: mark),+ };
                // SAFETY: output and detail are separate writable locals.
                let code = unsafe { $f($($arg,)* &raw mut out, &raw mut detail) };
                (code, vec![$(out.$field.to_bits()),+], detail)
            }};
            ($f:ident($($arg:expr),*)) => {{
                let mut out = RmSkyDayEvents { rise: mark, transit: mark, set: mark,
                    has_rise: -1, has_transit: -2, has_set: -3 };
                // SAFETY: outputs are separate writable locals; ctx is this call's live state.
                let code = unsafe { $f($($arg,)* &raw mut out, &raw mut detail) };
                let flags = [out.has_rise, out.has_transit, out.has_set]
                    .map(|v| u64::from(u32::from_ne_bytes(v.to_ne_bytes())));
                (code, vec![out.rise.to_bits(), out.transit.to_bits(), out.set.to_bits(), flags[0], flags[1], flags[2]], detail)
            }};
        }
        match row.function {
            "sun_position" => {
                invoke! { RmSkySunPositionValues { true_longitude, apparent_longitude, distance, right_ascension, declination } => rm_sky_sun_position(a[0]) }
            }
            "sun_rise_set" => invoke! { rm_sky_sun_rise_set(a[0], a[1], a[2], a[3]) },
            "rise_transit_set" => {
                invoke! { rm_sky_rise_transit_set(a[0], a[1], a[2], a[3], Some(body), ctx) }
            }
            "angular_separation" => {
                // SAFETY: output and detail are separate writable locals.
                let code = unsafe {
                    rm_sky_angular_separation(
                        a[0],
                        a[1],
                        a[2],
                        a[3],
                        &raw mut scalar,
                        &raw mut detail,
                    )
                };
                (code, vec![scalar.to_bits()], detail)
            }
            "julian_day" => {
                let year = a[0].to_string().parse::<i32>().unwrap();
                let month = a[1].to_string().parse::<u32>().unwrap();
                // SAFETY: output and detail are separate writable locals.
                let code = unsafe {
                    rm_sky_julian_day(year, month, a[2], &raw mut scalar, &raw mut detail)
                };
                (code, vec![scalar.to_bits()], detail)
            }
            _ => panic!("unexpected function {}", row.function),
        }
    }

    #[test]
    fn concurrent_fixture_calls() {
        let mut lines = include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .filter(|l| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let col = |name: &str| columns.iter().position(|c| *c == name).unwrap();
        let functions = [
            "sun_position",
            "angular_separation",
            "julian_day",
            "sun_rise_set",
            "rise_transit_set",
        ];
        let rows: Vec<_> = lines
            .filter_map(|line| {
                let cells: Vec<_> = line.split('\t').collect();
                let function = cells[col("function")];
                functions.contains(&function).then(|| Row {
                    function,
                    args: (1..=7).map(|i| cells[col(&format!("a{i}"))]).collect(),
                    error: cells[col("error")],
                })
            })
            .collect();
        for function in functions {
            assert!(
                rows.iter()
                    .any(|r| r.function == function && r.error.starts_with("InvalidInput:"))
            );
        }
        assert!(
            rows.iter()
                .any(|r| r.function == "rise_transit_set" && r.error == "NoValue")
        );
        for function in ["rise_transit_set", "sun_rise_set"] {
            assert!(
                rows.iter()
                    .any(|r| r.function == function && r.error == "Absent")
            );
        }
        let expected: Vec<_> = rows.iter().map(call).collect();
        std::thread::scope(|scope| {
            for thread in 0..4 {
                let rows = &rows;
                let expected = &expected;
                scope.spawn(move || {
                    for round in 0..3 {
                        for offset in 0..rows.len() {
                            let i = (thread * rows.len() / 4 + offset) % rows.len();
                            let got = call(&rows[i]);
                            assert_eq!(
                                got, expected[i],
                                "thread {thread} round {round} row {i}: {:?}",
                                rows[i]
                            );
                            assert_eq!(
                                got.2.expected_value.to_bits(),
                                expected[i].2.expected_value.to_bits()
                            );
                            assert_eq!(
                                got.2.found_value.to_bits(),
                                expected[i].2.found_value.to_bits()
                            );
                        }
                    }
                });
            }
        });
    }
}
