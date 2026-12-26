//! The C function `rm_sky_sun_times`: worked examples, the same bits as the Rust result, the error
//! codes with the argument name, and the null pointers.

use ricemath_sky_capi::{
    RM_SKY_DAY_KIND_NORMAL, RM_SKY_DAY_KIND_POLAR_NIGHT, RmSkyErrorDetail, RmSkySunTimesValues,
    rm_sky_sun_times,
};

fn detail() -> RmSkyErrorDetail {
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

fn run(month: i32, day: i32, args: [f64; 3]) -> (i32, RmSkySunTimesValues, RmSkyErrorDetail) {
    let mut out = core::mem::MaybeUninit::<RmSkySunTimesValues>::zeroed();
    let mut d = detail();
    // SAFETY: `out` and `d` are separate, aligned and writable for one value.
    let code = unsafe {
        rm_sky_sun_times(
            2026,
            month,
            day,
            args[0],
            args[1],
            args[2],
            out.as_mut_ptr(),
            &raw mut d,
        )
    };
    // SAFETY: zeroed memory is a valid value of this struct of numbers.
    (code, unsafe { out.assume_init() }, d)
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-4, "{a} is not near {b}");
}

#[test]
fn worked_example_london() {
    let (code, v, _) = run(6, 21, [1.0, 51.5, -0.1]);
    assert_eq!(code, 0);
    near(v.sunrise, 4.717_027);
    near(v.noon, 13.037_207);
    near(v.sunset, 21.357_295);
    near(v.day_length, 16.640_268);
    near(v.civil_dawn, 3.921_063);
    near(v.civil_dusk, 22.153_225);
    near(v.nautical_dawn, 2.677_480);
    near(v.nautical_dusk, 23.396_688);
    assert_eq!((v.has_astronomical_dawn, v.has_astronomical_dusk), (0, 0));
    assert!(v.astronomical_dawn.is_nan() && v.astronomical_dusk.is_nan());
    assert_eq!((v.has_sunrise, v.kind), (1, RM_SKY_DAY_KIND_NORMAL));
}

#[test]
fn worked_example_polar_night() {
    let (code, v, _) = run(12, 21, [1.0, 69.65, 18.96]);
    assert_eq!(code, 0);
    assert_eq!((v.has_sunrise, v.has_sunset), (0, 0));
    assert!(v.sunrise.is_nan() && v.sunset.is_nan());
    near(v.noon, 11.7034);
    near(v.civil_dawn, 9.520_183);
    near(v.civil_dusk, 13.886_392);
    near(v.nautical_dawn, 7.778_023);
    near(v.nautical_dusk, 15.628_532);
    near(v.astronomical_dawn, 6.471_635);
    near(v.astronomical_dusk, 16.934_894);
    assert_eq!((v.day_length, v.kind), (0.0, RM_SKY_DAY_KIND_POLAR_NIGHT));
}

#[test]
fn same_bits_as_rust() {
    for (month, day, args) in [
        (6_i32, 21_i32, [1.0, 51.5, -0.1]),
        (12, 21, [1.0, 69.65, 18.96]),
    ] {
        let (code, v, _) = run(month, day, args);
        assert_eq!(code, 0);
        let want = ricemath_sky::whole_task::sun_times(
            2026,
            u32::try_from(month).unwrap(),
            u32::try_from(day).unwrap(),
            args[0],
            args[1],
            args[2],
        )
        .unwrap();
        for ((value, has), expected) in [
            (v.sunrise, v.has_sunrise),
            (v.noon, v.has_noon),
            (v.sunset, v.has_sunset),
            (v.civil_dawn, v.has_civil_dawn),
            (v.civil_dusk, v.has_civil_dusk),
            (v.nautical_dawn, v.has_nautical_dawn),
            (v.nautical_dusk, v.has_nautical_dusk),
            (v.astronomical_dawn, v.has_astronomical_dawn),
            (v.astronomical_dusk, v.has_astronomical_dusk),
        ]
        .into_iter()
        .zip([
            want.sunrise,
            want.noon,
            want.sunset,
            want.civil_dawn,
            want.civil_dusk,
            want.nautical_dawn,
            want.nautical_dusk,
            want.astronomical_dawn,
            want.astronomical_dusk,
        ]) {
            assert_eq!(has, i32::from(expected.is_some()));
            if let Some(expected) = expected {
                assert_eq!(value.to_bits(), expected.to_bits());
            } else {
                assert!(value.is_nan());
            }
        }
        assert_eq!(v.day_length.to_bits(), want.day_length.to_bits());
        assert_eq!(v.delta_t.to_bits(), want.delta_t.to_bits());
        assert_eq!(
            v.kind,
            if month == 6 {
                RM_SKY_DAY_KIND_NORMAL
            } else {
                RM_SKY_DAY_KIND_POLAR_NIGHT
            }
        );
    }
}

#[test]
fn invalid_input_names_the_argument() {
    let (code, _, d) = run(13, 21, [1.0, 51.5, -0.1]);
    assert_eq!(code, 1 + 256 * 2);
    assert_eq!(d.field[..5], b"month".map(|b| i8::from_ne_bytes([b])));
    let (code, _, _) = run(-1, 21, [1.0, 51.5, -0.1]);
    assert_eq!(code, 1 + 256 * 2);
    let (code, _, _) = run(6, 21, [1.0, f64::NAN, -0.1]);
    assert_eq!(code, 1 + 256 * 5);
    let (code, _, _) = run(6, 21, [f64::INFINITY, 51.5, -0.1]);
    assert_eq!(code, 1 + 256 * 4);
}

#[test]
fn null_pointer_is_refused_and_null_detail_is_allowed() {
    // SAFETY: a null output is the case under test; the detail is a live local.
    let code = unsafe {
        let mut d = detail();
        rm_sky_sun_times(
            2026,
            6,
            21,
            1.0,
            51.5,
            -0.1,
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(code, 4 + 256 * 7);
    // SAFETY: a null detail is allowed.
    let code = unsafe {
        let mut out = core::mem::MaybeUninit::<RmSkySunTimesValues>::zeroed();
        rm_sky_sun_times(
            2026,
            6,
            21,
            1.0,
            51.5,
            -0.1,
            out.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
}
