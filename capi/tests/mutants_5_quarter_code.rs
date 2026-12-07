//! Quarter code checks through the exported search function and the core enum.

use ricemath_sky::{MoonQuarter, Quarter};
use ricemath_sky_capi::{
    RM_SKY_QUARTER_FIRST_QUARTER, RM_SKY_QUARTER_FULL, RM_SKY_QUARTER_LAST_QUARTER,
    RM_SKY_QUARTER_NEW, RmSkyMoonQuarter,
};

#[test]
fn quarter_constants_have_exact_values() {
    // Given the exported constants, when read, then each has its documented number.
    assert_eq!(RM_SKY_QUARTER_NEW, 0);
    assert_eq!(RM_SKY_QUARTER_FIRST_QUARTER, 1);
    assert_eq!(RM_SKY_QUARTER_FULL, 2);
    assert_eq!(RM_SKY_QUARTER_LAST_QUARTER, 3);
}

#[test]
fn every_valid_quarter_is_never_the_unknown_code() {
    // Given each current core variant, when converted, then the code is in 0..=3 and exact.
    for (quarter, code) in [
        (Quarter::New, RM_SKY_QUARTER_NEW),
        (Quarter::FirstQuarter, RM_SKY_QUARTER_FIRST_QUARTER),
        (Quarter::Full, RM_SKY_QUARTER_FULL),
        (Quarter::LastQuarter, RM_SKY_QUARTER_LAST_QUARTER),
    ] {
        let c = RmSkyMoonQuarter::from(MoonQuarter {
            quarter,
            jd_tt: 1.5,
        });
        assert_eq!(c.quarter, code);
        assert!((0..=3).contains(&c.quarter));
        assert_eq!(c.jd_tt, 1.5);
    }
}
