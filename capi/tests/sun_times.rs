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

fn run(args: [f64; 5]) -> (i32, RmSkySunTimesValues, RmSkyErrorDetail) {
    let mut out = core::mem::MaybeUninit::<RmSkySunTimesValues>::zeroed();
    let mut d = detail();
    // SAFETY: `out` and `d` are separate, aligned and writable for one value.
    let code = unsafe {
        rm_sky_sun_times(
            2026,
            args[0] as i32,
            args[1] as i32,
            args[2],
            args[3],
            args[4],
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
    let (code, v, _) = run([6.0, 21.0, 1.0, 51.5, -0.1]);
    assert_eq!(code, 0);
    near(v.sunrise, 4.717027);
    near(v.noon, 13.037207);
    near(v.sunset, 21.357295);
    near(v.day_length, 16.640268);
    near(v.civil_dawn, 3.921063);
    near(v.civil_dusk, 22.153225);
    near(v.nautical_dawn, 2.677480);
    near(v.nautical_dusk, 23.396688);
    assert_eq!((v.has_astronomical_dawn, v.has_astronomical_dusk), (0, 0));
    assert!(v.astronomical_dawn.is_nan() && v.astronomical_dusk.is_nan());
    assert_eq!((v.has_sunrise, v.kind), (1, RM_SKY_DAY_KIND_NORMAL));
}

#[test]
fn worked_example_polar_night() {
    let (code, v, _) = run([12.0, 21.0, 1.0, 69.65, 18.96]);
    assert_eq!(code, 0);
    assert_eq!((v.has_sunrise, v.has_sunset), (0, 0));
    assert!(v.sunrise.is_nan() && v.sunset.is_nan());
    near(v.noon, 11.7034);
    near(v.civil_dawn, 9.520183);
    near(v.civil_dusk, 13.886392);
    near(v.nautical_dawn, 7.778023);
    near(v.nautical_dusk, 15.628532);
    near(v.astronomical_dawn, 6.471635);
    near(v.astronomical_dusk, 16.934894);
    assert_eq!((v.day_length, v.kind), (0.0, RM_SKY_DAY_KIND_POLAR_NIGHT));
}

#[test]
fn same_bits_as_rust() {
    for args in [
        [6.0, 21.0, 1.0, 51.5, -0.1],
        [12.0, 21.0, 1.0, 69.65, 18.96],
    ] {
        let (code, v, _) = run(args);
        assert_eq!(code, 0);
        let want = ricemath_sky::whole_task::sun_times(
            2026,
            args[0] as u32,
            args[1] as u32,
            args[2],
            args[3],
            args[4],
        )
        .unwrap();
        assert_eq!(v.noon.to_bits(), want.noon.unwrap().to_bits());
        assert_eq!(v.day_length.to_bits(), want.day_length.to_bits());
        assert_eq!(v.delta_t.to_bits(), want.delta_t.to_bits());
        assert_eq!(
            v.sunrise.to_bits(),
            want.sunrise.unwrap_or(f64::NAN).to_bits()
        );
        assert_eq!(v.civil_dusk.to_bits(), want.civil_dusk.unwrap().to_bits());
    }
}

#[test]
fn invalid_input_names_the_argument() {
    let (code, _, d) = run([13.0, 21.0, 1.0, 51.5, -0.1]);
    assert_eq!(code, 1 + 256 * 2);
    assert_eq!(
        d.field[..5],
        [b'm', b'o', b'n', b't', b'h'].map(|b| b as i8)
    );
    let (code, _, _) = run([-1.0, 21.0, 1.0, 51.5, -0.1]);
    assert_eq!(code, 1 + 256 * 2);
    let (code, _, _) = run([6.0, 21.0, 1.0, f64::NAN, -0.1]);
    assert_eq!(code, 1 + 256 * 5);
    let (code, _, _) = run([6.0, 21.0, f64::INFINITY, 51.5, -0.1]);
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
