//! The position of the Moon: a truncated lunar series (60 terms in longitude and distance,
//! 60 in latitude), about 10 arcseconds.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! The coefficient tables are the constants below.
//!
//! Angles are radians. A longitude or a right ascension is in `[0, 2 pi)`. The distance is
//! in kilometres.

use crate::constants::{
    DAYS_PER_JULIAN_CENTURY, EARTH_EQUATORIAL_RADIUS_KM, J2000, JD_SPAN, SECONDS_PER_DAY,
};
use crate::error::{Error, check_delta_t, check_finite, check_jd, check_latitude};
use crate::frames::{
    Equatorial, EquatorialU, Horizontal, HorizontalU, ecl_eq_d, ecliptic_to_equatorial, eq_hor_d,
    equatorial_to_horizontal, gmst_d, greenwich_apparent_sidereal_time, mean_obliquity,
    mean_obliquity_d, nutation, nutation_d, pair2,
};
use crate::math::{deg_to_rad, wrap_tau};
use crate::uncertain::{
    Correlation, Dual, Field, Input, Measured, PropagatedField, UncertainError, check_corr,
    check_std, field, input, join, near_limit, output, run2, split,
};

/// The geocentric position of the Moon at a TT Julian day (equinox of the date).
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// Computed by [`moon_position`] from the truncated lunar series, with horizontal
/// parallax `asin(6378.14 / distance)` and the nutation-corrected equatorial position.
///
/// # Errors
///
/// [`moon_position`] rejects non-finite TT Julian days and dates more than
/// 365250 days from J2000.0 with [`Error::InvalidInput`].
///
/// # Example
///
/// ```
/// use ricemath_sky::moon::{MoonPosition, moon_position};
/// let m: MoonPosition = moon_position(2_451_545.0).unwrap();
/// assert!((356_000.0..=407_000.0).contains(&m.distance));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonPosition {
    /// The ecliptic longitude (mean equinox of the date, no nutation), radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub longitude: f64,
    /// The ecliptic latitude, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub latitude: f64,
    /// The distance between the centres of the Earth and the Moon, kilometres.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub distance: f64,
    /// The equatorial horizontal parallax, `asin(6378.14 / distance)`, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub parallax: f64,
    /// The apparent longitude: the longitude plus the nutation in longitude, radians in
    /// `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub apparent_longitude: f64,
    /// The apparent right ascension, radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub right_ascension: f64,
    /// The apparent declination, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub declination: f64,
}

/// Gives where the Moon is on the sky at a TT time, with its distance in kilometres. Use it for
/// moonrise, phases and eclipses.
///
/// The geocentric position of the Moon at a TT Julian day `jd_tt` (equinox of the date).
///
/// Citation: source: none read (see `spec/moon.yaml`); locator: missing; read: none.
///
/// With `T = (jd_tt - 2451545) / 36525` and the arguments in degrees, each of `L'`, `D`,
/// `M`, `M'`, `F`, `A1`, `A2` and `A3` is reduced with `fmod(x, 360)` before a term is
/// formed:
///
/// ```text
/// L' = 218.3164477 + 481267.88123421 T - 0.0015786 T^2 + T^3 / 538841 - T^4 / 65194000
/// D  = 297.8501921 + 445267.1114034 T - 0.0018819 T^2 + T^3 / 545868 - T^4 / 113065000
/// M  = 357.5291092 + 35999.0502909 T - 0.0001536 T^2 + T^3 / 24490000
/// M' = 134.9633964 + 477198.8675055 T + 0.0087414 T^2 + T^3 / 69699 - T^4 / 14712000
/// F  = 93.2720950 + 483202.0175233 T - 0.0036539 T^2 - T^3 / 3526000 + T^4 / 863310000
/// A1 = 119.75 + 131.849 T,  A2 = 53.09 + 479264.290 T,  A3 = 313.45 + 481266.484 T
/// E  = 1 - 0.002516 T - 0.0000074 T^2
/// ```
///
/// `Sl` (1e-6 degree) is sixty sine terms, `Sr` (1e-3 km) the sixty cosine terms of the
/// same arguments, and `Sb` (1e-6 degree) sixty sine terms. The argument of a term is
/// `D D + M M + M' M' + F F`. A term whose coefficient of `M` is `±1` is multiplied by
/// `E`, and one whose coefficient is `±2` by `E^2`. Then:
///
/// ```text
/// Sl += 3958 sin(A1) + 1962 sin(L' - F) + 318 sin(A2)
/// Sb += -2235 sin(L') + 382 sin(A3) + 175 sin(A1 - F) + 175 sin(A1 + F)
///     + 127 sin(L' - M') - 115 sin(L' + M')
/// longitude = fmod(L', 360) + Sl / 1e6
/// latitude = Sb / 1e6
/// distance = 385000.56 + Sr / 1000
/// parallax = asin(6378.14 / distance)
/// apparent longitude = longitude + nutation in longitude
/// ```
///
/// Sines and cosines take the argument after `fmod` of the degrees and the conversion to
/// radians. Both longitudes are reduced to `[0, 2 pi)`. The apparent right ascension and
/// declination are the equatorial coordinates of the apparent longitude and the latitude,
/// at the obliquity `mean obliquity + nutation in obliquity`.
///
/// `jd_tt` must be finite and at most 365250 days from J2000.0.
///
/// # Usage
///
/// Use this for the Moon's geocentric position, distance and parallax; use
/// [`crate::topocentric_equatorial`] to obtain a particular observer's direction.
/// `jd_tt` is a finite TT Julian day within 365250 days of J2000.0.
/// Angles are radians and distance is kilometres. The ecliptic longitude is
/// mean, while the apparent longitude and equatorial coordinates include nutation.
/// Do not supply UT1 or round the Julian day through `f32`; use `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"jd_tt"`: not finite, or more than 365250 days from J2000.0.
///
/// # Examples
///
/// ```
/// use ricemath_sky::moon_position;
/// let m = moon_position(2_451_545.0).unwrap();
/// assert!((356_000.0..=407_000.0).contains(&m.distance));
/// assert!((0.0..core::f64::consts::TAU).contains(&m.right_ascension));
/// ```
///
/// # See also
///
/// [`crate::moon_illumination`] gives phase geometry at the same TT date;
/// [`crate::moon_rise_set`] searches a UT1 day for horizon events;
/// [`crate::topocentric_equatorial`] corrects the geocentric direction for parallax.
///
/// Background: [Lunar theory](https://en.wikipedia.org/wiki/Lunar_theory).
///
/// # References
///
/// Method: `docs/methods/moon.md#moon_position`. Status: gap: the only named source (Meeus) was not read; fitted coefficients.
///
/// - Meeus, J. (edition not given in the spec), Astronomical Algorithms; not read: no one has read this work yet; locator: missing; read: none.
pub fn moon_position(jd_tt: f64) -> Result<MoonPosition, Error> {
    check_jd("jd_tt", jd_tt)?;
    let centuries = (jd_tt - J2000) / DAYS_PER_JULIAN_CENTURY;
    let arg = series_arguments(centuries);
    let (longitude_sum, distance_sum) = longitude_distance_sums(&arg);
    let latitude_sum = latitude_series(&arg);
    let longitude_deg = arg.mean_longitude + longitude_sum / 1_000_000.0;
    let latitude = deg_to_rad(latitude_sum / 1_000_000.0);
    let distance = 385_000.56 + distance_sum / 1_000.0;
    let longitude = wrap_tau(deg_to_rad(longitude_deg));
    let parallax = libm::asin(EARTH_EQUATORIAL_RADIUS_KM / distance);
    let nut = nutation(jd_tt)?;
    let apparent_longitude = wrap_tau(longitude + nut.longitude);
    let obliquity = mean_obliquity(jd_tt)? + nut.obliquity;
    let equatorial = ecliptic_to_equatorial(apparent_longitude, latitude, obliquity)?;
    Ok(MoonPosition {
        longitude,
        latitude,
        distance,
        parallax,
        apparent_longitude,
        right_ascension: equatorial.right_ascension,
        declination: equatorial.declination,
    })
}

/// Longitude (sine) and distance (cosine) terms `(D, M, M', F, l, r)`.
///
/// `l` is in units of 1e-6 degree and `r` is in units of 1e-3 km.
const LONGITUDE_DISTANCE: [(i32, i32, i32, i32, i32, i32); 60] = [
    (0, 0, 1, 0, 6_288_774, -20_905_355),
    (2, 0, -1, 0, 1_274_027, -3_699_111),
    (2, 0, 0, 0, 658_314, -2_955_968),
    (0, 0, 2, 0, 213_618, -569_925),
    (0, 1, 0, 0, -185_116, 48_888),
    (0, 0, 0, 2, -114_332, -3_149),
    (2, 0, -2, 0, 58_793, 246_158),
    (2, -1, -1, 0, 57_066, -152_138),
    (2, 0, 1, 0, 53_322, -170_733),
    (2, -1, 0, 0, 45_758, -204_586),
    (0, 1, -1, 0, -40_923, -129_620),
    (1, 0, 0, 0, -34_720, 108_743),
    (0, 1, 1, 0, -30_383, 104_755),
    (2, 0, 0, -2, 15_327, 10_321),
    (0, 0, 1, 2, -12_528, 0),
    (0, 0, 1, -2, 10_980, 79_661),
    (4, 0, -1, 0, 10_675, -34_782),
    (0, 0, 3, 0, 10_034, -23_210),
    (4, 0, -2, 0, 8_548, -21_636),
    (2, 1, -1, 0, -7_888, 24_208),
    (2, 1, 0, 0, -6_766, 30_824),
    (1, 0, -1, 0, -5_163, -8_379),
    (1, 1, 0, 0, 4_987, -16_675),
    (2, -1, 1, 0, 4_036, -12_831),
    (2, 0, 2, 0, 3_994, -10_445),
    (4, 0, 0, 0, 3_861, -11_650),
    (2, 0, -3, 0, 3_665, 14_403),
    (0, 1, -2, 0, -2_689, -7_003),
    (2, 0, -1, 2, -2_602, 0),
    (2, -1, -2, 0, 2_390, 10_056),
    (1, 0, 1, 0, -2_348, 6_322),
    (2, -2, 0, 0, 2_236, -9_884),
    (0, 1, 2, 0, -2_120, 5_751),
    (0, 2, 0, 0, -2_069, 0),
    (2, -2, -1, 0, 2_048, -4_950),
    (2, 0, 1, -2, -1_773, 4_130),
    (2, 0, 0, 2, -1_595, 0),
    (4, -1, -1, 0, 1_215, -3_958),
    (0, 0, 2, 2, -1_110, 0),
    (3, 0, -1, 0, -892, 3_258),
    (2, 1, 1, 0, -810, 2_616),
    (4, -1, -2, 0, 759, -1_897),
    (0, 2, -1, 0, -713, -2_117),
    (2, 2, -1, 0, -700, 2_354),
    (2, 1, -2, 0, 691, 0),
    (2, -1, 0, -2, 596, 0),
    (4, 0, 1, 0, 549, -1_423),
    (0, 0, 4, 0, 537, -1_117),
    (4, -1, 0, 0, 520, -1_571),
    (1, 0, -2, 0, -487, -1_739),
    (2, 1, 0, -2, -399, 0),
    (0, 0, 2, -2, -381, -4_421),
    (1, 1, 1, 0, 351, 0),
    (3, 0, -2, 0, -340, 0),
    (4, 0, -3, 0, 330, 0),
    (2, -1, 2, 0, 327, 0),
    (0, 2, 1, 0, -323, 1_165),
    (1, 1, -1, 0, 299, 0),
    (2, 0, 3, 0, 294, 0),
    (2, 0, -1, -2, 0, 8_752),
];

/// Latitude (sine) terms `(D, M, M', F, b)`, with `b` in units of 1e-6 degree.
const LATITUDE: [(i32, i32, i32, i32, i32); 60] = [
    (0, 0, 0, 1, 5_128_122),
    (0, 0, 1, 1, 280_602),
    (0, 0, 1, -1, 277_693),
    (2, 0, 0, -1, 173_237),
    (2, 0, -1, 1, 55_413),
    (2, 0, -1, -1, 46_271),
    (2, 0, 0, 1, 32_573),
    (0, 0, 2, 1, 17_198),
    (2, 0, 1, -1, 9_266),
    (0, 0, 2, -1, 8_822),
    (2, -1, 0, -1, 8_216),
    (2, 0, -2, -1, 4_324),
    (2, 0, 1, 1, 4_200),
    (2, 1, 0, -1, -3_359),
    (2, -1, -1, 1, 2_463),
    (2, -1, 0, 1, 2_211),
    (2, -1, -1, -1, 2_065),
    (0, 1, -1, -1, -1_870),
    (4, 0, -1, -1, 1_828),
    (0, 1, 0, 1, -1_794),
    (0, 0, 0, 3, -1_749),
    (0, 1, -1, 1, -1_565),
    (1, 0, 0, 1, -1_491),
    (0, 1, 1, 1, -1_475),
    (0, 1, 1, -1, -1_410),
    (0, 1, 0, -1, -1_344),
    (1, 0, 0, -1, -1_335),
    (0, 0, 3, 1, 1_107),
    (4, 0, 0, -1, 1_021),
    (4, 0, -1, 1, 833),
    (0, 0, 1, -3, 777),
    (4, 0, -2, 1, 671),
    (2, 0, 0, -3, 607),
    (2, 0, 2, -1, 596),
    (2, -1, 1, -1, 491),
    (2, 0, -2, 1, -451),
    (0, 0, 3, -1, 439),
    (2, 0, 2, 1, 422),
    (2, 0, -3, -1, 421),
    (2, 1, -1, 1, -366),
    (2, 1, 0, 1, -351),
    (4, 0, 0, 1, 331),
    (2, -1, 1, 1, 315),
    (2, -2, 0, -1, 302),
    (0, 0, 1, 3, -283),
    (2, 1, 1, -1, -229),
    (1, 1, 0, -1, 223),
    (1, 1, 0, 1, 223),
    (0, 1, -2, -1, -220),
    (2, 1, -1, -1, -220),
    (1, 0, 1, 1, -185),
    (2, -1, -2, -1, 181),
    (0, 1, 2, 1, -177),
    (4, 0, -2, -1, 176),
    (4, -1, -1, -1, 166),
    (1, 0, 1, -1, -164),
    (4, 0, 1, -1, 132),
    (1, 0, -1, -1, -119),
    (4, -1, 0, -1, 115),
    (2, -2, 0, 1, 107),
];

struct SeriesArguments {
    mean_longitude: f64,
    elongation: f64,
    solar_anomaly: f64,
    lunar_anomaly: f64,
    latitude_argument: f64,
    additive_one: f64,
    additive_two: f64,
    additive_three: f64,
    eccentricity: f64,
}

fn reduce_degrees(degrees: f64) -> f64 {
    libm::fmod(degrees, 360.0)
}

fn series_arguments(t: f64) -> SeriesArguments {
    SeriesArguments {
        mean_longitude: polynomial_argument(
            t,
            218.316_447_7,
            481_267.881_234_21,
            -0.001_578_6,
            1.0 / 538_841.0,
            -1.0 / 65_194_000.0,
        ),
        elongation: polynomial_argument(
            t,
            297.850_192_1,
            445_267.111_403_4,
            -0.001_881_9,
            1.0 / 545_868.0,
            -1.0 / 113_065_000.0,
        ),
        solar_anomaly: polynomial_argument(
            t,
            357.529_109_2,
            35_999.050_290_9,
            -0.000_153_6,
            1.0 / 24_490_000.0,
            0.0,
        ),
        lunar_anomaly: polynomial_argument(
            t,
            134.963_396_4,
            477_198.867_505_5,
            0.008_741_4,
            1.0 / 69_699.0,
            -1.0 / 14_712_000.0,
        ),
        latitude_argument: polynomial_argument(
            t,
            93.272_095_0,
            483_202.017_523_3,
            -0.003_653_9,
            -1.0 / 3_526_000.0,
            1.0 / 863_310_000.0,
        ),
        additive_one: reduce_degrees(119.75 + 131.849 * t),
        additive_two: reduce_degrees(53.09 + 479_264.290 * t),
        additive_three: reduce_degrees(313.45 + 481_266.484 * t),
        eccentricity: libm::fma(libm::fma(-0.000_007_4, t, -0.002_516), t, 1.0),
    }
}

fn polynomial_argument(
    t: f64,
    constant: f64,
    linear: f64,
    square: f64,
    cube: f64,
    fourth: f64,
) -> f64 {
    // Fused Horner steps limit roundoff in the large arguments far from J2000.0.
    let higher = libm::fma(libm::fma(fourth, t, cube), t, square);
    reduce_degrees(libm::fma(libm::fma(higher, t, linear), t, constant))
}

/// `E` to the power `|M|` (a term with no solar anomaly is unchanged).
const fn eccentricity_weight(eccentricity: f64, solar_coeff: i32) -> f64 {
    let mut weight = 1.0;
    let mut power = solar_coeff.unsigned_abs();
    while power > 0 {
        weight *= eccentricity;
        power -= 1;
    }
    weight
}

fn term_angle(
    arg: &SeriesArguments,
    elongation_n: i32,
    anomaly_n: i32,
    lunar_n: i32,
    node_n: i32,
) -> f64 {
    deg_to_rad(
        f64::from(elongation_n) * arg.elongation
            + f64::from(anomaly_n) * arg.solar_anomaly
            + f64::from(lunar_n) * arg.lunar_anomaly
            + f64::from(node_n) * arg.latitude_argument,
    )
}

fn sin_deg(degrees: f64) -> f64 {
    libm::sin(deg_to_rad(degrees))
}

fn longitude_distance_sums(arg: &SeriesArguments) -> (f64, f64) {
    let mut longitude_sum = 0.0;
    let mut distance_sum = 0.0;
    for &(elongation_n, anomaly_n, lunar_n, node_n, sine_coeff, cosine_coeff) in &LONGITUDE_DISTANCE
    {
        let angle = term_angle(arg, elongation_n, anomaly_n, lunar_n, node_n);
        let weight = eccentricity_weight(arg.eccentricity, anomaly_n);
        longitude_sum += f64::from(sine_coeff) * weight * libm::sin(angle);
        distance_sum += f64::from(cosine_coeff) * weight * libm::cos(angle);
    }
    longitude_sum += 3_958.0 * sin_deg(arg.additive_one)
        + 1_962.0 * sin_deg(arg.mean_longitude - arg.latitude_argument)
        + 318.0 * sin_deg(arg.additive_two);
    (longitude_sum, distance_sum)
}

fn latitude_series(arg: &SeriesArguments) -> f64 {
    let mut sum = 0.0;
    for &(elongation_n, anomaly_n, lunar_n, node_n, sine_coeff) in &LATITUDE {
        let angle = term_angle(arg, elongation_n, anomaly_n, lunar_n, node_n);
        let weight = eccentricity_weight(arg.eccentricity, anomaly_n);
        sum += f64::from(sine_coeff) * weight * libm::sin(angle);
    }
    let mean = arg.mean_longitude;
    let node = arg.latitude_argument;
    let lunar = arg.lunar_anomaly;
    sum - 2_235.0 * sin_deg(mean)
        + 382.0 * sin_deg(arg.additive_three)
        + 175.0 * sin_deg(arg.additive_one - node)
        + 175.0 * sin_deg(arg.additive_one + node)
        + 127.0 * sin_deg(mean - lunar)
        - 115.0 * sin_deg(mean + lunar)
}
/// The Moon's apparent topocentric right ascension and declination, radians.
/// # Usage
/// Supply UT1, `TT - UT1` in seconds, geodetic latitude (north positive) and longitude
/// (east positive) in radians, and ellipsoid height in metres. RA is in `[0, 2 pi)`.
/// No refraction.
/// # Errors
/// [`Error::InvalidInput`] in order: `jd_ut1` non-finite or outside J2000 +/-365250 days;
/// `delta_t` non-finite or magnitude above 1e6 seconds;
/// `latitude` outside `[-pi/2, pi/2]` or non-finite; `longitude` non-finite;
/// `height_m` non-finite or outside `[-10000, 100000]`; then converted `jd_tt`.
/// # Examples
/// ```
/// let q = ricemath_sky::moon::moon_topocentric(2_451_545.0, 64.0, 0.5, 0.0, 0.0).unwrap();
/// assert!((0.0..core::f64::consts::TAU).contains(&q.right_ascension));
/// ```
/// # See also
/// [`moon_position`], [`moon_horizontal`].
///
/// Citation: source: none read (see `spec/moon_local.yaml`); locator: missing; read: none.
///
/// # References
///
/// Method: `docs/methods/moon.md#moon_topocentric`. Status: gap: no source named; no derivation yet.
///
/// - This repository (algorithm).
pub fn moon_topocentric(
    jd_ut1: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
    height_m: f64,
) -> Result<Equatorial, Error> {
    check_jd("jd_ut1", jd_ut1)?;
    check_delta_t("delta_t", delta_t)?;
    check_latitude("latitude", latitude)?;
    check_finite("longitude", longitude)?;
    crate::parallax::geocentric_observer(latitude, height_m)?;
    let tt = crate::time::tt_from_ut1(jd_ut1, delta_t)?;
    let m = moon_position(tt)?;
    let lst = wrap_tau(greenwich_apparent_sidereal_time(jd_ut1, tt)? + wrap_tau(longitude));
    crate::parallax::topocentric_equatorial(
        m.right_ascension,
        m.declination,
        m.distance,
        latitude,
        height_m,
        lst,
    )
}
/// The Moon's topocentric azimuth (north through east) and altitude, radians.
/// # Usage
/// Inputs and units follow [`moon_topocentric`].
/// Azimuth is in `[0, 2 pi)`; altitude is in `[-pi/2, pi/2]`, without refraction.
/// # Errors
/// [`Error::InvalidInput`] with the argument order, names and bounds of
/// [`moon_topocentric`], including the converted TT check after all arguments.
/// # Examples
/// ```
/// let q = ricemath_sky::moon::moon_horizontal(2_451_545.0, 64.0, 0.5, 0.0, 0.0).unwrap();
/// assert!(q.altitude.abs() <= core::f64::consts::FRAC_PI_2);
/// ```
/// # See also
/// [`moon_topocentric`] gives the parallax-corrected equatorial coordinates.
///
/// Citation: source: none read (see `spec/moon_local.yaml`); locator: missing; read: none.
///
/// # References
///
/// Method: `docs/methods/moon.md#moon_horizontal`. Status: gap: no source named; no derivation yet.
///
/// - This repository (algorithm).
pub fn moon_horizontal(
    jd_ut1: f64,
    delta_t: f64,
    latitude: f64,
    longitude: f64,
    height_m: f64,
) -> Result<Horizontal, Error> {
    let q = moon_topocentric(jd_ut1, delta_t, latitude, longitude, height_m)?;
    let tt = crate::time::tt_from_ut1(jd_ut1, delta_t)?;
    let lst = wrap_tau(greenwich_apparent_sidereal_time(jd_ut1, tt)? + wrap_tau(longitude));
    equatorial_to_horizontal(lst - q.right_ascension, q.declination, latitude)
}

// Numbers with an uncertainty: the `_u` and `_propagate` forms. The series, the wrap of an angle
// to `[0, 2 pi)` and the removal of whole turns have no seam: a wrap changes a value by a whole
// turn and no derivative.

/// The uncertain form of [`MoonPosition`]: each output is available or has a reason.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonPositionU {
    /// The ecliptic longitude, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub longitude: Field<f64>,
    /// The ecliptic latitude, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub latitude: Field<f64>,
    /// The distance, kilometres.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub distance: Field<f64>,
    /// The horizontal parallax, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub parallax: Field<f64>,
    /// The apparent longitude, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub apparent_longitude: Field<f64>,
    /// The apparent right ascension, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub right_ascension: Field<f64>,
    /// The apparent declination, radians.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub declination: Field<f64>,
}

struct DualArgs<const N: usize> {
    mean_longitude: Dual<N>,
    elongation: Dual<N>,
    solar_anomaly: Dual<N>,
    lunar_anomaly: Dual<N>,
    latitude_argument: Dual<N>,
    additive_one: Dual<N>,
    additive_two: Dual<N>,
    additive_three: Dual<N>,
    eccentricity: Dual<N>,
}

/// An argument in degrees with its derivative; the value keeps the turns removed.
fn poly_d<const N: usize>(t: Dual<N>, c: [f64; 5]) -> Dual<N> {
    let p = (((t * c[4] + c[3]) * t + c[2]) * t + c[1]) * t + c[0];
    Dual {
        v: reduce_degrees(p.v),
        g: p.g,
    }
}

fn dual_args<const N: usize>(t: Dual<N>) -> DualArgs<N> {
    let lin = |a: f64, b: f64| {
        let p = t * b + a;
        Dual {
            v: reduce_degrees(p.v),
            g: p.g,
        }
    };
    DualArgs {
        mean_longitude: poly_d(
            t,
            [
                218.316_447_7,
                481_267.881_234_21,
                -0.001_578_6,
                1.0 / 538_841.0,
                -1.0 / 65_194_000.0,
            ],
        ),
        elongation: poly_d(
            t,
            [
                297.850_192_1,
                445_267.111_403_4,
                -0.001_881_9,
                1.0 / 545_868.0,
                -1.0 / 113_065_000.0,
            ],
        ),
        solar_anomaly: poly_d(
            t,
            [
                357.529_109_2,
                35_999.050_290_9,
                -0.000_153_6,
                1.0 / 24_490_000.0,
                0.0,
            ],
        ),
        lunar_anomaly: poly_d(
            t,
            [
                134.963_396_4,
                477_198.867_505_5,
                0.008_741_4,
                1.0 / 69_699.0,
                -1.0 / 14_712_000.0,
            ],
        ),
        latitude_argument: poly_d(
            t,
            [
                93.272_095_0,
                483_202.017_523_3,
                -0.003_653_9,
                -1.0 / 3_526_000.0,
                1.0 / 863_310_000.0,
            ],
        ),
        additive_one: lin(119.75, 131.849),
        additive_two: lin(53.09, 479_264.290),
        additive_three: lin(313.45, 481_266.484),
        eccentricity: (t * -0.000_007_4 + -0.002_516) * t + 1.0,
    }
}

fn term_angle_d<const N: usize>(arg: &DualArgs<N>, d: i32, m: i32, l: i32, f: i32) -> Dual<N> {
    (arg.elongation * f64::from(d)
        + arg.solar_anomaly * f64::from(m)
        + arg.lunar_anomaly * f64::from(l)
        + arg.latitude_argument * f64::from(f))
    .deg_to_rad()
}

fn weight_d<const N: usize>(ecc: Dual<N>, solar_coeff: i32) -> Dual<N> {
    let mut w = Dual::c(1.0);
    for _ in 0..solar_coeff.unsigned_abs() {
        w = w * ecc;
    }
    w
}

fn sin_deg_d<const N: usize>(x: Dual<N>) -> Dual<N> {
    x.deg_to_rad().sin()
}

/// The seven outputs of [`moon_position`] with their derivatives, in the order of the fields.
pub(crate) fn moon_position_d<const N: usize>(jd: Dual<N>) -> [Dual<N>; 7] {
    let t = (jd + -J2000) / DAYS_PER_JULIAN_CENTURY;
    let arg = dual_args(t);
    let mut ls = Dual::c(0.0);
    let mut ds = Dual::c(0.0);
    for &(d, m, l, f, sc, cc) in &LONGITUDE_DISTANCE {
        let angle = term_angle_d(&arg, d, m, l, f);
        let w = weight_d(arg.eccentricity, m);
        ls = ls + (w * angle.sin()) * f64::from(sc);
        ds = ds + (w * angle.cos()) * f64::from(cc);
    }
    ls = ls
        + sin_deg_d(arg.additive_one) * 3_958.0
        + sin_deg_d(arg.mean_longitude - arg.latitude_argument) * 1_962.0
        + sin_deg_d(arg.additive_two) * 318.0;
    let mut bs = Dual::c(0.0);
    for &(d, m, l, f, sc) in &LATITUDE {
        let angle = term_angle_d(&arg, d, m, l, f);
        bs = bs + (weight_d(arg.eccentricity, m) * angle.sin()) * f64::from(sc);
    }
    let (mean, node, lunar) = (arg.mean_longitude, arg.latitude_argument, arg.lunar_anomaly);
    bs = bs - sin_deg_d(mean) * 2_235.0
        + sin_deg_d(arg.additive_three) * 382.0
        + sin_deg_d(arg.additive_one - node) * 175.0
        + sin_deg_d(arg.additive_one + node) * 175.0
        + sin_deg_d(mean - lunar) * 127.0
        - sin_deg_d(mean + lunar) * 115.0;
    let longitude = (mean + ls / 1_000_000.0).deg_to_rad();
    let latitude = (bs / 1_000_000.0).deg_to_rad();
    let distance = ds / 1_000.0 + 385_000.56;
    let ratio = EARTH_EQUATORIAL_RADIUS_KM / distance.v;
    // d asin(a / r) = -a / r^2 / sqrt(1 - (a / r)^2) dr
    let k = -ratio / distance.v / libm::sqrt(1.0 - ratio * ratio);
    let parallax = Dual {
        v: libm::asin(ratio),
        g: distance.g.map(|g| k * g),
    };
    let (dpsi, deps) = nutation_d(jd);
    let apparent = longitude + dpsi;
    let [ra, dec] = ecl_eq_d(apparent, latitude, mean_obliquity_d(jd) + deps);
    [longitude, latitude, distance, parallax, apparent, ra, dec]
}

const MOON_POSITION_IN: [Input; 1] = [input!("jd_tt", J2000 - JD_SPAN, J2000 + JD_SPAN)];

fn run_moon_position(
    m: &[Measured<f64>; 1],
    corr: Option<&Correlation<1>>,
    strict: bool,
) -> Result<[PropagatedField<1>; 7], UncertainError> {
    let (x, u) = split(m);
    check_std(&u, &MOON_POSITION_IN)?;
    if let Some(c) = corr {
        check_corr(c)?;
    }
    let p = moon_position(x[0])?;
    let d = moon_position_d(Dual::<1>::var(x[0], 0));
    let w = near_limit(&x, &u, &MOON_POSITION_IN);
    let o = |v: f64, g: Dual<1>| output(v, g.g, &u, corr, &MOON_POSITION_IN, w, strict);
    let [d0, d1, d2, d3, d4, d5, d6] = d;
    Ok([
        o(p.longitude, d0),
        o(p.latitude, d1),
        o(p.distance, d2),
        o(p.parallax, d3),
        o(p.apparent_longitude, d4),
        o(p.right_ascension, d5),
        o(p.declination, d6),
    ])
}

/// Uncertain form of [`moon_position`]: one [`Measured`] TT Julian day. The values have the bits
/// of the plain result.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Give an exact day as `Measured::exact`. A standard deviation is in days.
///
/// # Errors
///
/// The error of the plain call, or a bad standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_sky::moon::moon_position_u;
/// use ricemath_sky::uncertain::Measured;
/// let r = moon_position_u(Measured::new(2_451_545.0, 1e-4).unwrap()).unwrap();
/// assert!(r.distance.is_ok());
/// ```
///
/// # See also
///
/// [`moon_position`]
///
/// # References
///
/// Same as [`moon_position`]: see its references. Status: gap: same as `moon_position`, which is a gap.
pub fn moon_position_u(jd_tt: Measured<f64>) -> Result<MoonPositionU, UncertainError> {
    let [a, b, c, d, e, f, g] = run_moon_position(&[jd_tt], None, false)?;
    Ok(MoonPositionU {
        longitude: field(a),
        latitude: field(b),
        distance: field(c),
        parallax: field(d),
        apparent_longitude: field(e),
        right_ascension: field(f),
        declination: field(g),
    })
}

/// The `_propagate` form of [`moon_position`]: arrays of value and standard deviation, an
/// optional correlation matrix, and the full gradient of each output.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Pass the value, the standard deviation and, optionally, a matrix. The outputs are in
/// radians, and the distance is in kilometres.
///
/// # Errors
///
/// The error of the plain call, a bad standard deviation or a bad correlation matrix.
///
/// # Examples
///
/// ```
/// let r = ricemath_sky::moon::moon_position_propagate([2_451_545.0], [1e-4], None).unwrap();
/// assert!(r[2].is_ok());
/// ```
///
/// # See also
///
/// [`moon_position`], [`moon_position_u`]
///
/// # References
///
/// Same as [`moon_position`]: see its references. Status: gap: same as `moon_position`, which is a gap.
pub fn moon_position_propagate(
    x: [f64; 1],
    u: [f64; 1],
    corr: Option<&Correlation<1>>,
) -> Result<[PropagatedField<1>; 7], UncertainError> {
    let m = join(&x, &u, &MOON_POSITION_IN)?;
    run_moon_position(&m, corr, true)
}

const MOON_LOCAL_IN: [Input; 5] = [
    input!("jd_ut1", J2000 - JD_SPAN, J2000 + JD_SPAN),
    input!("delta_t", -1e6, 1e6),
    input!(
        "latitude",
        -core::f64::consts::FRAC_PI_2,
        core::f64::consts::FRAC_PI_2
    ),
    input!("longitude", f64::NEG_INFINITY, f64::INFINITY),
    input!("height_m", -10_000.0, 100_000.0),
];

/// Topocentric right ascension, declination and local sidereal time, with derivatives.
fn moon_topocentric_d(x: [Dual<5>; 5]) -> ([Dual<5>; 2], Dual<5>) {
    let [j, dt, lat, lon, h] = x;
    let tt = j + dt / SECONDS_PER_DAY;
    let m = moon_position_d(tt);
    let (dpsi, deps) = nutation_d(tt);
    let eps = mean_obliquity_d(tt) + deps;
    let lst = gmst_d(j) + dpsi * eps.cos() + lon;
    (crate::parallax::topo_d(m[5], m[6], m[2], lat, h, lst), lst)
}

fn run_moon_topocentric(
    m: &[Measured<f64>; 5],
    corr: Option<&Correlation<5>>,
    strict: bool,
) -> Result<[PropagatedField<5>; 2], UncertainError> {
    run2(
        &MOON_LOCAL_IN,
        m,
        corr,
        strict,
        |[j, dt, lat, lon, h]| {
            moon_topocentric(j, dt, lat, lon, h).map(|q| (q.right_ascension, q.declination))
        },
        |x| moon_topocentric_d(x).0,
    )
}
pair2!(
    "moon",
    "moon_topocentric",
    moon_topocentric_u,
    moon_topocentric_propagate,
    run_moon_topocentric,
    MOON_LOCAL_IN,
    5,
    EquatorialU {
        right_ascension,
        declination
    },
    jd_ut1 = "2451545.0",
    delta_t = "64.0",
    latitude = "0.5",
    longitude = "0.1",
    height_m = "100.0"
);

fn run_moon_horizontal(
    m: &[Measured<f64>; 5],
    corr: Option<&Correlation<5>>,
    strict: bool,
) -> Result<[PropagatedField<5>; 2], UncertainError> {
    run2(
        &MOON_LOCAL_IN,
        m,
        corr,
        strict,
        |[j, dt, lat, lon, h]| moon_horizontal(j, dt, lat, lon, h).map(|q| (q.azimuth, q.altitude)),
        |x| {
            let ([ra, dec], lst) = moon_topocentric_d(x);
            eq_hor_d(lst - ra, dec, x[2])
        },
    )
}
pair2!(
    "moon",
    "moon_horizontal",
    moon_horizontal_u,
    moon_horizontal_propagate,
    run_moon_horizontal,
    MOON_LOCAL_IN,
    5,
    HorizontalU { azimuth, altitude },
    jd_ut1 = "2451545.0",
    delta_t = "64.0",
    latitude = "0.5",
    longitude = "0.1",
    height_m = "100.0"
);

#[rustfmt::skip]
#[path = "generated/moon.rs"]
mod forms;
pub use forms::*;
