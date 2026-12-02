#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_sky as core_sky;

    fn check(number: u32, args: &[f64], expected: &[f64]) {
        let mut out = vec![123.0];
        let mut detail = ZERO_DETAIL;
        assert_eq!(call(number, args, &mut out, &mut detail), 0);
        assert_eq!(out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), expected.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
        assert_eq!(detail, ZERO_DETAIL);
        STATE.with(|s| s.borrow_mut().args = args.to_vec());
        assert_eq!(run(number), 0);
        STATE.with(|s| assert_eq!(s.borrow().out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), expected.iter().map(|x| x.to_bits()).collect::<Vec<_>>()));
    }

    #[test]
    fn all_functions_match_core() -> Result<(), core_sky::Error> {
        let jd = core_sky::julian_day(2024, 6, 21.0)?;
        let delta = core_sky::delta_t(2024.5)?;
        let tt = core_sky::tt_from_ut1(jd, delta)?;
        let latitude = 51.48 * (core::f64::consts::PI / 180.0);
        macro_rules! scalar { ($n:expr, $f:ident, $($a:expr),+) => { check($n, &[$($a),+], &[core_sky::$f($($a),+)?]); }; }
        macro_rules! fields { ($n:expr, $f:ident, [$($a:expr),+], $($field:ident),+) => { let v = core_sky::$f($($a),+)?; check($n, &[$($a),+], &[$(v.$field),+]); }; }
        let date = core_sky::calendar_date(jd)?;
        check(0, &[jd], &[f64::from(date.year), f64::from(date.month), date.day]);
        scalar!(1, delta_t, 2024.5);
        scalar!(2, tt_from_ut1, jd, delta);
        scalar!(3, ut1_from_tt, tt, delta);
        scalar!(4, mean_obliquity, tt);
        fields!(5, nutation, [tt], longitude, obliquity);
        fields!(6, ecliptic_to_equatorial, [1.0, 0.1, 0.4], right_ascension, declination);
        fields!(7, equatorial_to_horizontal, [1.0, 0.1, latitude], azimuth, altitude);
        scalar!(8, greenwich_mean_sidereal_time, jd);
        scalar!(9, greenwich_apparent_sidereal_time, jd, tt);
        scalar!(10, angular_separation, 1.0, 0.1, 2.0, 0.2);
        fields!(11, sun_position, [tt], true_longitude, apparent_longitude, distance, right_ascension, declination);
        fields!(12, moon_position, [tt], longitude, latitude, distance, parallax, apparent_longitude, right_ascension, declination);
        fields!(13, geocentric_observer, [latitude, 0.0], rho_sin, rho_cos);
        fields!(14, topocentric_equatorial, [1.0, 0.1, 384000.0, latitude, 0.0, 2.0], right_ascension, declination);
        scalar!(15, refraction_from_apparent, 0.1, 1010.0, 10.0);
        scalar!(16, refraction_from_true, 0.1, 1010.0, 10.0);
        scalar!(17, phase_angle, 1.0, 149600000.0, 384000.0);
        scalar!(18, illuminated_fraction, 1.0);
        scalar!(19, bright_limb_angle, 1.0, 0.1, 2.0, 0.2);
        fields!(20, moon_illumination, [tt], elongation, phase_angle, illuminated_fraction);
        let quarter = core_sky::next_moon_quarter(tt)?;
        let q = match quarter.quarter { core_sky::Quarter::New => 0, core_sky::Quarter::FirstQuarter => 1, core_sky::Quarter::Full => 2, core_sky::Quarter::LastQuarter => 3 };
        check(21, &[tt], &[f64::from(q), quarter.jd_tt]);
        for (n, events) in [(22, core_sky::sun_rise_set(jd, delta, latitude, 0.0)?), (23, core_sky::moon_rise_set(jd, delta, latitude, 0.0)?), (24, core_sky::twilight(jd, delta, latitude, 0.0, core_sky::Twilight::Astronomical)?)] {
            let args = if n == 24 { vec![jd, delta, latitude, 0.0, 2.0] } else { vec![jd, delta, latitude, 0.0] };
            check(n, &args, &[events.rise.unwrap_or(f64::NAN), events.transit.unwrap_or(f64::NAN), events.set.unwrap_or(f64::NAN), f64::from(events.rise.is_some()), f64::from(events.transit.is_some()), f64::from(events.set.is_some())]);
        }
        check(25, &[2024.0, 6.0, 21.0], &[jd]);
        Ok(())
    }

    #[test]
    fn errors_and_state() {
        for (n, args, code, reason) in [(26, vec![], 100, "callback not implemented"), (27, vec![], 100, "unknown function"), (1, vec![2024.0, 0.0], 100, "wrong argument count"), (25, vec![2024.5, 6.0, 21.0], 100, "invalid integer argument"), (25, vec![2024.0, 13.0, 1.0], 513, "")] {
            STATE.with(|s| { let mut s = s.borrow_mut(); s.args = args; s.out = vec![1.0]; });
            assert_eq!(run(n), code);
            STATE.with(|s| { let s = s.borrow(); assert!(s.out.is_empty()); assert_eq!(s.detail.code, code); assert_eq!(text(&s.detail.field), if code == 513 { "month" } else { "" }); if code == 100 { assert_eq!(text(&s.detail.reason), reason); } });
        }
        let _ptr = args_ptr(3);
        STATE.with(|s| assert_eq!(s.borrow().args, vec![0.0; 3]));
        assert_eq!(rm_sky_wasm_result_len(), 0);
    }

    fn text(chars: &[core::ffi::c_char]) -> String { chars.iter().take_while(|c| **c != 0).map(|c| char::from(c.to_ne_bytes()[0])).collect() }
    #[test]
    fn names_and_metadata() {
        let mut names: Vec<_> = include_str!("../../capi/include/ricemath_sky.h").lines().filter_map(|l| l.strip_prefix("int32_t rm_sky_").and_then(|l| l.split('(').next())).take(27).collect();
        names.swap(25, 26);
        assert_eq!(FUNCTION_NAMES.iter().map(|n| n.to_str().unwrap_or("")).collect::<Vec<_>>(), names);
        assert_eq!(kind_name(100), c"bad_call".as_ptr());
        // SAFETY: the C helpers return static NUL-terminated strings.
        assert_eq!(unsafe { CStr::from_ptr(kind_name(513)) }, c"invalid_input");
        // SAFETY: the C helper returns a static NUL-terminated version string.
        assert_eq!(unsafe { CStr::from_ptr(rm_sky_version()) }.to_str(), Ok(core_sky::VERSION));
        assert_eq!(rm_sky_wasm_function_count(), 27);
        assert_eq!(rm_sky_wasm_function_name(27), 0);
        assert_eq!(core::mem::size_of::<RmSkyErrorDetail>(), 208);
        assert_eq!(core::mem::offset_of!(RmSkyErrorDetail, field), 48);
        assert_eq!(core::mem::offset_of!(RmSkyErrorDetail, reason), 80);
    }
}
