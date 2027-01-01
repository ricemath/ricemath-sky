//! The phase angle, the illuminated fraction and the position angle of the bright limb of the Moon.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! The phase angle is the angle at the Moon between the directions of the Sun and of the Earth.
//! The illuminated fraction is `cos(i / 2)^2`: the form `(1 + cos i) / 2` cancels when `i` is
//! near `pi` (design point C7 of `PLAN.md`). The position angle of the bright limb is measured
//! from the north towards the east and lies in `[0, 2 pi)`.

use core::f64::consts::PI;

use crate::error::{Error, check_finite, check_latitude, invalid};
use crate::frames::pair1;
use crate::math::wrap_tau;
use crate::uncertain::{
    Correlation, Input, Measured, Propagated, Uncertain, UncertainError, input, join, run1,
};

/// Rejects an angle that is not finite or not inside `[0, pi]`.
fn check_zero_pi(name: &'static str, v: f64) -> Result<(), Error> {
    if v.is_finite() && (0.0..=PI).contains(&v) {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and in [0, pi]"))
    }
}

/// Rejects a distance that is not finite or not greater than zero.
fn check_distance(name: &'static str, v: f64) -> Result<(), Error> {
    if v.is_finite() && v > 0.0 {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Gives the angle Sun-Moon-Earth, seen from the Moon, from the elongation and the distances. Use
/// it to find how lit the Moon is.
///
/// The phase angle of the Moon, radians in `[0, pi]`:
///
/// Citation: source: none read (see `spec/illumination.yaml`); locator: missing; read: none.
///
/// ```text
/// i = atan2(R sin(psi), Delta - R cos(psi))
/// ```
///
/// `psi` is the elongation (the angle at the Earth between the Sun and the Moon), `R` is
/// `sun_distance_km` and `Delta` is `moon_distance_km`. Elongation 0 with the Moon nearer than
/// the Sun gives `pi` (new Moon); elongation `pi` gives a phase angle near 0 (full Moon).
///
/// # Usage
///
/// Use this when elongation and geocentric Sun and Moon distances are known;
/// use [`crate::moon_illumination`] to compute them from a date.
/// `elongation` is finite radians in `[0, pi]`; both distances are finite,
/// strictly positive kilometres. Convert a Sun distance in au before calling.
/// Do not confuse elongation at Earth with phase angle at the Moon:
/// for the usual nearer Moon, zero elongation gives phase angle `pi`.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"elongation"` must be finite and in `[0, pi]`;
/// `"sun_distance_km"` and `"moon_distance_km"` must each be finite and greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_sky::phase_angle;
/// let i = phase_angle(0.0, 150_000_000.0, 400_000.0).unwrap();
/// assert!((i - core::f64::consts::PI).abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`illuminated_fraction`] converts phase angle to a disc fraction;
/// [`crate::moon_illumination`] computes the geometry from a TT date.
///
/// Background: [Phase angle](https://en.wikipedia.org/wiki/Phase_angle_(astronomy)).
///
/// # References
///
/// Method: `docs/methods/illumination.md#phase_angle`. Status: complete.
///
/// - This repository (derived).
pub fn phase_angle(
    elongation: f64,
    sun_distance_km: f64,
    moon_distance_km: f64,
) -> Result<f64, Error> {
    check_zero_pi("elongation", elongation)?;
    check_distance("sun_distance_km", sun_distance_km)?;
    check_distance("moon_distance_km", moon_distance_km)?;
    let s = libm::sin(elongation);
    let c = libm::cos(elongation);
    // atan2 is scale invariant: divide both distances by the larger one so no product overflows.
    let scale = if sun_distance_km > moon_distance_km {
        sun_distance_km
    } else {
        moon_distance_km
    };
    // Ordinary distances need no rescaling.
    let difference = moon_distance_km - sun_distance_km;
    let (sun, moon, gap) = if scale > 1.0e100 || scale < 1.0e-100 {
        (
            sun_distance_km / scale,
            moon_distance_km / scale,
            difference / scale,
        )
    } else {
        (sun_distance_km, moon_distance_km, difference)
    };
    // Near conjunction with comparable distances, 1 - cos(psi) loses its small
    // value. Use 2 sin(psi/2)^2 and subtract the distances before adding it.
    let denominator = if c > 0.5 && libm::fabs(gap) < 0.5 * sun {
        let half = libm::sin(elongation / 2.0);
        gap + sun * (2.0 * half * half)
    } else {
        moon - sun * c
    };
    Ok(libm::atan2(sun * s, denominator))
}

/// Gives how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit), from the phase angle.
///
/// The illuminated fraction of the disc, from 0 at a new Moon to 1 at a full Moon:
///
/// Citation: source: none read (see `spec/illumination.yaml`); locator: missing; read: none.
///
/// ```text
/// k = cos(i / 2)^2
/// ```
///
/// `i` is the phase angle in radians. Squaring the cosine of the half angle keeps the relative
/// accuracy when `i` is near `pi`, where `(1 + cos i) / 2` cancels.
///
/// # Usage
///
/// Use this for the lit fraction when the phase angle is already known;
/// use [`crate::moon_illumination`] when starting from a date.
/// `phase_angle` must be finite radians in `[0, pi]`, not elongation or degrees.
/// Zero means full illumination, while `pi` means new Moon. The half-angle
/// form preserves small fractions near new Moon.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"phase_angle"`: not finite, or outside `[0, pi]`.
///
/// # Examples
///
/// ```
/// use ricemath_sky::illuminated_fraction;
/// let full = illuminated_fraction(0.0).unwrap();
/// assert!((full - 1.0).abs() < 1e-15);
/// let half = illuminated_fraction(core::f64::consts::FRAC_PI_2).unwrap();
/// assert!((half - 0.5).abs() <= 2.0 * f64::EPSILON);
/// ```
///
/// # See also
///
/// [`phase_angle`] derives the input from elongation and distances;
/// [`crate::moon_illumination`] computes the fraction at a TT date.
///
/// Background: [Lunar phase](https://en.wikipedia.org/wiki/Lunar_phase).
///
/// # References
///
/// Method: `docs/methods/illumination.md#illuminated_fraction`. Status: complete.
///
/// - This repository (derived).
pub fn illuminated_fraction(phase_angle: f64) -> Result<f64, Error> {
    check_zero_pi("phase_angle", phase_angle)?;
    let half = libm::cos(phase_angle / 2.0);
    Ok(half * half)
}

/// Gives which way the lit edge of the Moon points, from the positions of the Sun and the Moon.
/// Use it to draw the Moon with the right tilt.
///
/// The position angle of the bright limb, radians in `[0, 2 pi)`, from the north towards the east:
///
/// Citation: source: none read (see `spec/illumination.yaml`); locator: missing; read: none.
///
/// ```text
/// chi = atan2(cos(d0) sin(a0 - a), sin(d0) cos(d) - cos(d0) sin(d) cos(a0 - a))
/// ```
///
/// `(a0, d0)` is the equatorial place of the Sun and `(a, d)` is the place of the Moon.
///
/// # Usage
///
/// Use this to orient the bright limb from Sun and Moon equatorial positions;
/// use [`illuminated_fraction`] for the amount of illuminated disc instead.
/// Both right ascensions must be finite radians; both declinations must be
/// finite radians in `[-pi/2, pi/2]`. Use positions in the same frame.
/// The result is measured north through east, not a phase angle.
/// At coincident or opposite directions, the limb orientation has no unique value.
///
/// # Errors
///
/// [`Error::InvalidInput`], in argument order: `"sun_right_ascension"` must be finite;
/// `"sun_declination"` must be finite and in `[-pi/2, pi/2]`; `"moon_right_ascension"`
/// must be finite; `"moon_declination"` must be finite and in `[-pi/2, pi/2]`.
///
/// # Examples
///
/// ```
/// use ricemath_sky::bright_limb_angle;
/// let chi = bright_limb_angle(1.0, 0.4, 1.0, 0.0).unwrap();
/// assert!(chi.abs() < 1e-15);
/// ```
///
/// # See also
///
/// [`crate::sun_position`] and [`crate::moon_position`] supply apparent equatorial
/// positions; [`illuminated_fraction`] gives the lit fraction rather than orientation.
///
/// Background: [Position angle](https://en.wikipedia.org/wiki/Position_angle).
///
/// # References
///
/// Method: `docs/methods/illumination.md#bright_limb_angle`. Status: gap: the only named source (Meeus) was not read; no derivation yet.
///
/// - Meeus, J. (edition not given in the spec), Astronomical Algorithms; not read: no one has read this work yet; locator: missing; read: none.
pub fn bright_limb_angle(
    sun_right_ascension: f64,
    sun_declination: f64,
    moon_right_ascension: f64,
    moon_declination: f64,
) -> Result<f64, Error> {
    check_finite("sun_right_ascension", sun_right_ascension)?;
    check_latitude("sun_declination", sun_declination)?;
    check_finite("moon_right_ascension", moon_right_ascension)?;
    check_latitude("moon_declination", moon_declination)?;
    let da = sun_right_ascension - moon_right_ascension;
    if !da.is_finite() {
        return Err(invalid(
            "moon_right_ascension",
            "the difference of the right ascensions is too large",
        ));
    }
    let (s0, c0) = (libm::sin(sun_declination), libm::cos(sun_declination));
    let (s, c) = (libm::sin(moon_declination), libm::cos(moon_declination));
    let (sa, ca) = (libm::sin(da), libm::cos(da));
    Ok(wrap_tau(libm::atan2(c0 * sa, s0 * c - c0 * s * ca)))
}

// ---------------------------------------------------------------------------------------------
// Numbers with an uncertainty: the `_u` and `_propagate` forms of the functions above.
// The value is the plain result (same bits); the gradient is exact. The scaling of the two
// distances in `phase_angle` does not change a value or a derivative. No seam.
// ---------------------------------------------------------------------------------------------

const ZP: (f64, f64) = (0.0, PI);
const LAT: (f64, f64) = (-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2);

const PHASE_IN: [Input; 3] = [
    input!("elongation", ZP.0, ZP.1),
    input!("sun_distance_km", 0.0, f64::INFINITY),
    input!("moon_distance_km", 0.0, f64::INFINITY),
];
fn run_phase(
    m: &[Measured<f64>; 3],
    corr: Option<&Correlation<3>>,
    strict: bool,
) -> Result<Propagated<f64, 3>, UncertainError> {
    run1(
        &PHASE_IN,
        m,
        corr,
        strict,
        |[e, s, d]| phase_angle(e, s, d),
        |[e, s, d]| (s * e.sin()).atan2(d - s * e.cos()),
    )
}
pair1!(
    "illumination",
    "phase_angle",
    phase_angle_u,
    phase_angle_propagate,
    run_phase,
    PHASE_IN,
    3,
    elongation = "1.0",
    sun_distance_km = "149597870.7",
    moon_distance_km = "384400.0"
);

const FRACTION_IN: [Input; 1] = [input!("phase_angle", ZP.0, ZP.1)];
fn run_fraction(
    m: &[Measured<f64>; 1],
    corr: Option<&Correlation<1>>,
    strict: bool,
) -> Result<Propagated<f64, 1>, UncertainError> {
    run1(
        &FRACTION_IN,
        m,
        corr,
        strict,
        |[a]| illuminated_fraction(a),
        |[a]| {
            let half = (a / 2.0).cos();
            half * half
        },
    )
}
pair1!(
    "illumination",
    "illuminated_fraction",
    illuminated_fraction_u,
    illuminated_fraction_propagate,
    run_fraction,
    FRACTION_IN,
    1,
    phase_angle = "1.0"
);

const LIMB_IN: [Input; 4] = [
    input!("sun_right_ascension", f64::NEG_INFINITY, f64::INFINITY),
    input!("sun_declination", LAT.0, LAT.1),
    input!("moon_right_ascension", f64::NEG_INFINITY, f64::INFINITY),
    input!("moon_declination", LAT.0, LAT.1),
];
fn run_limb(
    m: &[Measured<f64>; 4],
    corr: Option<&Correlation<4>>,
    strict: bool,
) -> Result<Propagated<f64, 4>, UncertainError> {
    run1(
        &LIMB_IN,
        m,
        corr,
        strict,
        |[a, b, c, d]| bright_limb_angle(a, b, c, d),
        |[ra0, d0, ra, d]| {
            let da = ra0 - ra;
            let (s0, c0, s, c) = (d0.sin(), d0.cos(), d.sin(), d.cos());
            let (sa, ca) = (da.sin(), da.cos());
            (c0 * sa).atan2(s0 * c - c0 * s * ca)
        },
    )
}
pair1!(
    "illumination",
    "bright_limb_angle",
    bright_limb_angle_u,
    bright_limb_angle_propagate,
    run_limb,
    LIMB_IN,
    4,
    sun_right_ascension = "1.0",
    sun_declination = "0.2",
    moon_right_ascension = "1.3",
    moon_declination = "0.1"
);

#[rustfmt::skip]
#[path = "generated/illumination.rs"]
mod forms;
pub use forms::*;
