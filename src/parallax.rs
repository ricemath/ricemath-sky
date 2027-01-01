//! The observer on the Earth ellipsoid, and the topocentric right ascension and declination
//! of a near body.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! [`geocentric_observer`] gives `rho sin(phi')` and `rho cos(phi')` in Earth equatorial
//! radii. [`topocentric_equatorial`] subtracts that observer vector from the body vector in
//! the hour-angle frame, so a body near the observer has no quadrant fault (design point C7
//! of `PLAN.md`). Angles are in radians. A right ascension is in `[0, 2 pi)`.

use crate::constants::{EARTH_EQUATORIAL_RADIUS_KM, EARTH_FLATTENING};
use crate::error::{Error, check_finite, check_latitude, invalid};
use crate::frames::{Equatorial, EquatorialU, pair2};
use crate::math::wrap_tau;
use crate::uncertain::{
    Correlation, Dual, Input, Measured, PropagatedField, UncertainError, field, input, join, run2,
};

/// The position of an observer in Earth equatorial radii: `rho sin(phi')` and `rho cos(phi')`.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// `phi'` is the geocentric latitude. `rho_sin` is the distance from the equator plane and
/// `rho_cos` is the distance from the polar axis, both in units of
/// [`crate::constants::EARTH_EQUATORIAL_RADIUS_KM`]. [`geocentric_observer`] computes them
/// from the geodetic latitude and the height above the ellipsoid.
///
/// # Errors
///
/// [`geocentric_observer`] returns [`Error::InvalidInput`] when the latitude or the height
/// is outside its domain. A value of this struct has passed those checks.
///
/// # Example
///
/// ```
/// use ricemath_sky::parallax::{ObserverPosition, geocentric_observer};
/// let o: ObserverPosition = geocentric_observer(0.0, 0.0).unwrap();
/// assert!(o.rho_sin.abs() < 1e-15 && (o.rho_cos - 1.0).abs() < 1e-15);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObserverPosition {
    /// `rho sin(phi')`, the distance from the equator plane, in equatorial radii.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub rho_sin: f64,
    /// `rho cos(phi')`, the distance from the polar axis, in equatorial radii.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub rho_cos: f64,
}

/// Lowest accepted height above the ellipsoid, metres.
const HEIGHT_MIN_M: f64 = -10_000.0;

/// Highest accepted height above the ellipsoid, metres.
const HEIGHT_MAX_M: f64 = 100_000.0;

/// Smallest accepted geocentric distance of a body, kilometres.
const DISTANCE_MIN_KM: f64 = 10_000.0;

/// Metres in one kilometre: the height is added in units of the equatorial radius.
const METRES_PER_KM: f64 = 1_000.0;

fn check_height(height_m: f64) -> Result<(), Error> {
    if height_m.is_finite() && (HEIGHT_MIN_M..=HEIGHT_MAX_M).contains(&height_m) {
        Ok(())
    } else {
        Err(invalid(
            "height_m",
            "must be finite and in [-10000, 100000] metres",
        ))
    }
}

fn check_distance(distance_km: f64) -> Result<(), Error> {
    if distance_km.is_finite() && distance_km >= DISTANCE_MIN_KM {
        Ok(())
    } else {
        Err(invalid(
            "distance_km",
            "must be finite and at least 10000 km",
        ))
    }
}

/// `rho sin(phi')` and `rho cos(phi')` for a latitude and height that already passed the checks.
fn observer_position(latitude: f64, height_m: f64) -> ObserverPosition {
    let (sin_lat, cos_lat) = (libm::sin(latitude), libm::cos(latitude));
    let one_minus_f = 1.0 - EARTH_FLATTENING;
    let u = libm::atan2(one_minus_f * sin_lat, cos_lat);
    let h = height_m / (EARTH_EQUATORIAL_RADIUS_KM * METRES_PER_KM);
    ObserverPosition {
        rho_sin: one_minus_f * libm::sin(u) + h * sin_lat,
        rho_cos: libm::cos(u) + h * cos_lat,
    }
}

/// Gives the place of an observer as seen from the centre of the Earth, for the flattened shape
/// of the Earth. Use it before the parallax correction.
///
/// The geocentric position of an observer on the Earth ellipsoid, in equatorial radii.
///
/// Citation: source: none read (see `spec/parallax.yaml`); locator: missing; read: none.
///
/// `latitude` is the geodetic latitude in radians, positive to the north. `height_m` is the
/// height above the ellipsoid in metres. With the flattening `f` =
/// [`crate::constants::EARTH_FLATTENING`] and the equatorial radius `a` =
/// [`crate::constants::EARTH_EQUATORIAL_RADIUS_KM`]:
///
/// ```text
/// u = atan2((1 - f) sin(latitude), cos(latitude))
/// h = height_m / (1000 a)
/// rho_sin = (1 - f) sin(u) + h sin(latitude)
/// rho_cos = cos(u) + h cos(latitude)
/// ```
///
/// `latitude` must be finite and in `[-pi/2, pi/2]`. `height_m` must be finite and in
/// `[-10000, 100000]` metres.
///
/// # Usage
///
/// Use this for the observer vector in Earth equatorial radii; use
/// [`topocentric_equatorial`] to apply the correction directly to a body.
/// Geodetic `latitude` is finite radians in `[-pi/2, pi/2]`, positive north;
/// `height_m` is finite metres above the ellipsoid in `[-10000, 100000]`.
/// Do not supply geocentric latitude or a height in kilometres.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"latitude"` not finite or outside
/// `[-pi/2, pi/2]`; `"height_m"` not finite or outside `[-10000, 100000]` metres.
///
/// # Examples
///
/// ```
/// use ricemath_sky::geocentric_observer;
/// // The equator at height 0: rho sin = 0 and rho cos = 1, to 1e-15.
/// let o = geocentric_observer(0.0, 0.0).unwrap();
/// assert!(o.rho_sin.abs() < 1e-15 && (o.rho_cos - 1.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`topocentric_equatorial`] uses this observer model to correct a direction;
/// [`crate::equatorial_to_horizontal`] rotates a direction into the local sky.
///
/// Background: [Geodetic coordinates](https://en.wikipedia.org/wiki/Geodetic_coordinates).
///
/// # References
///
/// Method: `docs/methods/parallax.md#geocentric_observer`. Status: gap: the only named source (Meeus) was not read; no derivation yet.
///
/// - Meeus, J. (edition not given in the spec), Astronomical Algorithms; not read: no one has read this work yet; locator: missing; read: none.
pub fn geocentric_observer(latitude: f64, height_m: f64) -> Result<ObserverPosition, Error> {
    check_latitude("latitude", latitude)?;
    check_height(height_m)?;
    Ok(observer_position(latitude, height_m))
}

/// Gives where a near body, such as the Moon, appears from your place and not from the centre of
/// the Earth. Use it for a body that is close.
///
/// The topocentric right ascension and declination of a body at a known distance.
///
/// Citation: source: none read (see `spec/parallax.yaml`); locator: missing; read: none.
///
/// The geocentric direction (`right_ascension`, `declination`) is corrected for the parallax
/// of an observer at geodetic `latitude`, height `height_m` and local sidereal time
/// `local_sidereal_time`. `distance_km` is the geocentric distance of the body in kilometres.
/// The place is the direction of the body vector minus the observer vector in the hour-angle
/// frame. `rho_sin` and `rho_cos` come from [`geocentric_observer`], `a` is
/// [`crate::constants::EARTH_EQUATORIAL_RADIUS_KM`], and `dec` is the declination:
///
/// ```text
/// s = a / distance_km,  H = local_sidereal_time - right_ascension
/// x = cos(dec) cos(H) - rho_cos s,  y = cos(dec) sin(H),  z = sin(dec) - rho_sin s
/// right ascension' = local_sidereal_time - atan2(y, x), wrapped to [0, 2 pi)
/// declination' = atan2(z, hypot(x, y))
/// ```
///
/// The `atan2` of the two components has no quadrant fault for a body near the observer.
/// Inputs, in order: `right_ascension` finite; `declination` finite and in `[-pi/2, pi/2]`;
/// `distance_km` finite and at least `10000` km; `latitude` finite and in `[-pi/2, pi/2]`;
/// `height_m` finite and in `[-10000, 100000]` metres; `local_sidereal_time` finite.
///
/// # Usage
///
/// Use this to correct geocentric coordinates for observer parallax; use
/// [`crate::equatorial_to_horizontal`] afterward for azimuth and altitude.
/// All angles are radians. `right_ascension` and `local_sidereal_time` are finite;
/// `declination` and geodetic `latitude` are finite in `[-pi/2, pi/2]`.
/// `distance_km` is finite geocentric kilometres, at least 10000; `height_m` is
/// finite metres above the ellipsoid in `[-10000, 100000]`.
/// Use local sidereal time, including east-positive longitude, rather than
/// Greenwich sidereal time. Do not mix the height and distance units.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first argument that fails, in the order of
/// the arguments: `"right_ascension"`, `"declination"`, `"distance_km"`, `"latitude"`,
/// `"height_m"`, `"local_sidereal_time"`.
///
/// # Examples
///
/// ```
/// use ricemath_sky::topocentric_equatorial;
/// // Equatorial zenith (hour angle 0, declination 0, height 0): unchanged to 1e-15 rad.
/// let q = topocentric_equatorial(1.0, 0.0, 1_000_000.0, 0.0, 0.0, 1.0).unwrap();
/// assert!(q.declination.abs() < 1e-15);
/// assert!((q.right_ascension - 1.0).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`geocentric_observer`] exposes the observer vector;
/// [`crate::moon_position`] supplies geocentric lunar coordinates and distance;
/// [`crate::equatorial_to_horizontal`] gives azimuth and altitude after correction.
///
/// Background: [Parallax](https://en.wikipedia.org/wiki/Parallax).
///
/// # References
///
/// Method: `docs/methods/parallax.md#topocentric_equatorial`. Status: gap: the only named source (Meeus) was not read; no derivation yet.
///
/// - Meeus, J. (edition not given in the spec), Astronomical Algorithms; not read: no one has read this work yet; locator: missing; read: none.
pub fn topocentric_equatorial(
    right_ascension: f64,
    declination: f64,
    distance_km: f64,
    latitude: f64,
    height_m: f64,
    local_sidereal_time: f64,
) -> Result<Equatorial, Error> {
    check_finite("right_ascension", right_ascension)?;
    check_latitude("declination", declination)?;
    check_distance(distance_km)?;
    check_latitude("latitude", latitude)?;
    check_height(height_m)?;
    check_finite("local_sidereal_time", local_sidereal_time)?;
    let observer = observer_position(latitude, height_m);
    let (sin_dec, cos_dec) = (libm::sin(declination), libm::cos(declination));
    let hour = local_sidereal_time - right_ascension;
    if !hour.is_finite() {
        return Err(invalid(
            "local_sidereal_time",
            "the hour angle is too large",
        ));
    }
    let (sin_h, cos_h) = (libm::sin(hour), libm::cos(hour));
    let scale = EARTH_EQUATORIAL_RADIUS_KM / distance_km;
    let x = cos_dec * cos_h - observer.rho_cos * scale;
    let y = cos_dec * sin_h;
    let z = sin_dec - observer.rho_sin * scale;
    Ok(Equatorial {
        right_ascension: wrap_tau(local_sidereal_time - libm::atan2(y, x)),
        declination: libm::atan2(z, libm::hypot(x, y)),
    })
}

// ---------------------------------------------------------------------------------------------
// Numbers with an uncertainty: the `_u` and `_propagate` forms. Every piece is smooth, so there
// is no seam. The wrap of the right ascension does not change a derivative. The atan2 has no
// slope only where both its arguments are 0, which the distance limit keeps away from the body
// vector of a real input.
// ---------------------------------------------------------------------------------------------

/// The result of [`geocentric_observer_u`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObserverPositionU {
    /// `rho sin(phi')`, in equatorial radii.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub rho_sin: crate::uncertain::Field<f64>,
    /// `rho cos(phi')`, in equatorial radii.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub rho_cos: crate::uncertain::Field<f64>,
}

const HALF_PI: f64 = core::f64::consts::FRAC_PI_2;

pub(crate) fn observer_d<const N: usize>(lat: Dual<N>, height_m: Dual<N>) -> (Dual<N>, Dual<N>) {
    let one_minus_f = 1.0 - EARTH_FLATTENING;
    let (sin_lat, cos_lat) = (lat.sin(), lat.cos());
    let u = (sin_lat * one_minus_f).atan2(cos_lat);
    let h = height_m / (EARTH_EQUATORIAL_RADIUS_KM * METRES_PER_KM);
    (u.sin() * one_minus_f + h * sin_lat, u.cos() + h * cos_lat)
}

const OBSERVER_IN: [Input; 2] = [
    input!("latitude", -HALF_PI, HALF_PI),
    input!("height_m", HEIGHT_MIN_M, HEIGHT_MAX_M),
];
fn run_observer(
    m: &[Measured<f64>; 2],
    corr: Option<&Correlation<2>>,
    strict: bool,
) -> Result<[PropagatedField<2>; 2], UncertainError> {
    run2(
        &OBSERVER_IN,
        m,
        corr,
        strict,
        |[a, h]| geocentric_observer(a, h).map(|o| (o.rho_sin, o.rho_cos)),
        |[a, h]| {
            let (s, c) = observer_d(a, h);
            [s, c]
        },
    )
}
pair2!(
    "parallax",
    "geocentric_observer",
    geocentric_observer_u,
    geocentric_observer_propagate,
    run_observer,
    OBSERVER_IN,
    2,
    ObserverPositionU { rho_sin, rho_cos },
    latitude = "0.5",
    height_m = "100.0"
);

/// Topocentric right ascension and declination with derivatives.
pub(crate) fn topo_d<const N: usize>(
    ra: Dual<N>,
    dec: Dual<N>,
    d: Dual<N>,
    lat: Dual<N>,
    h: Dual<N>,
    lst: Dual<N>,
) -> [Dual<N>; 2] {
    let (rho_sin, rho_cos) = observer_d(lat, h);
    // scale = a / distance_km; d scale = -a / distance_km^2 d distance_km
    let scale = Dual {
        v: EARTH_EQUATORIAL_RADIUS_KM / d.v,
        g: d.g.map(|g| -EARTH_EQUATORIAL_RADIUS_KM / (d.v * d.v) * g),
    };
    let (sin_dec, cos_dec) = (dec.sin(), dec.cos());
    let hour = lst - ra;
    let x = cos_dec * hour.cos() + -(rho_cos * scale);
    let y = cos_dec * hour.sin();
    let z = sin_dec + -(rho_sin * scale);
    [lst + -y.atan2(x), z.atan2(x.hypot(y))]
}

const TOPO_IN: [Input; 6] = [
    input!("right_ascension", f64::NEG_INFINITY, f64::INFINITY),
    input!("declination", -HALF_PI, HALF_PI),
    input!("distance_km", DISTANCE_MIN_KM, f64::INFINITY),
    input!("latitude", -HALF_PI, HALF_PI),
    input!("height_m", HEIGHT_MIN_M, HEIGHT_MAX_M),
    input!("local_sidereal_time", f64::NEG_INFINITY, f64::INFINITY),
];
fn run_topo(
    m: &[Measured<f64>; 6],
    corr: Option<&Correlation<6>>,
    strict: bool,
) -> Result<[PropagatedField<6>; 2], UncertainError> {
    run2(
        &TOPO_IN,
        m,
        corr,
        strict,
        |[ra, dec, d, lat, h, lst]| {
            topocentric_equatorial(ra, dec, d, lat, h, lst)
                .map(|q| (q.right_ascension, q.declination))
        },
        |[ra, dec, d, lat, h, lst]| topo_d(ra, dec, d, lat, h, lst),
    )
}
pair2!(
    "parallax",
    "topocentric_equatorial",
    topocentric_equatorial_u,
    topocentric_equatorial_propagate,
    run_topo,
    TOPO_IN,
    6,
    EquatorialU {
        right_ascension,
        declination
    },
    right_ascension = "1.0",
    declination = "0.2",
    distance_km = "384400.0",
    latitude = "0.5",
    height_m = "100.0",
    local_sidereal_time = "1.5"
);

#[rustfmt::skip]
#[path = "generated/parallax.rs"]
mod forms;
pub use forms::*;
