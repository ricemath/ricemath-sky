//! Lunar eclipse reference replay and geometric properties.
use ricemath_sky::phases::{lunar_shadow_radii, next_lunar_eclipse};

#[test]
fn shadow_and_eclipse_exist() {
    let (umbra, penumbra) = lunar_shadow_radii(2_451_545.0).unwrap();
    assert!(umbra > 0.0 && umbra < penumbra);
    assert!(next_lunar_eclipse(2_451_545.0).unwrap().jd_tt > 2_451_545.0);
}
