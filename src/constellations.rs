//! Constellation lookup: the boundary row that holds an equatorial direction.
//!
//! Citation: source: none (no external source text was read); locator: missing; read: none.
//!
//! The crate has no boundary table: no table with a clear licence was available. The caller
//! gives the rows, in the frame of the mean equator and equinox of B1875.0, in which the IAU
//! boundaries are arcs of constant right ascension and declination (from memory: Delporte 1930;
//! Roman 1987 gives the lookup by such rows; neither was read). A row is a region bounded in
//! right ascension whose declination reaches down from the rows before it to `dec_low`: the
//! rows are ordered north to south, and the first row that holds the direction wins.

use core::f64::consts::{FRAC_PI_2, TAU};

use crate::error::{Error, check_finite, check_latitude, invalid};
use crate::frames::precess_equatorial;
use crate::math::wrap_tau;

/// The Julian day (TT) of the Besselian epoch B1875.0,
/// `2415020.31352 + (1875 - 1900) * 365.242198781`.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
pub const JD_B1875: f64 = 2_415_020.313_52 - 25.0 * 365.242_198_781;

/// One boundary row in the B1875.0 frame. It holds the directions with
/// `ra_low <= right ascension < ra_high` and `declination >= dec_low`.
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConstellationBoundary {
    /// The least right ascension (included), radians in `[0, 2 pi)`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub ra_low: f64,
    /// The greatest right ascension (excluded), radians in `(ra_low, 2 pi]`. A region across
    /// right ascension 0 takes two rows.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub ra_high: f64,
    /// The least declination (included), radians in `[-pi/2, pi/2]`.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub dec_low: f64,
    /// The label of the constellation, for example `*b"UMi"`. It is returned as given.
    ///
    /// Citation: source: none (no external source text was read); locator: missing; read: none.
    pub abbreviation: [u8; 3],
}

/// Checks every row and the north to south order.
fn check_boundaries(rows: &[ConstellationBoundary]) -> Result<(), Error> {
    let mut previous = FRAC_PI_2;
    for row in rows {
        if !(row.ra_low >= 0.0 && row.ra_low < row.ra_high && row.ra_high <= TAU) {
            return Err(invalid(
                "boundaries",
                "each row needs 0 <= ra_low < ra_high <= 2 pi",
            ));
        }
        if !(row.dec_low >= -FRAC_PI_2 && row.dec_low <= previous) {
            return Err(invalid(
                "boundaries",
                "dec_low must be in [-pi/2, pi/2] and must not increase",
            ));
        }
        previous = row.dec_low;
    }
    Ok(())
}

/// The label of the first row of `boundaries` that holds a direction given in the B1875.0
/// frame, or `None` when no row holds it (an empty or partial table).
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Angles are radians in the mean equatorial frame of B1875.0. Any finite right ascension is
/// reduced to `[0, 2 pi)`. No precession is applied.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"right_ascension"` not finite; `"declination"` not
/// finite or `|declination| > pi/2`; `"boundaries"`: a row outside its ranges, or rows not
/// ordered by non-increasing `dec_low`.
///
/// # Examples
///
/// ```
/// use ricemath_sky::constellations::{ConstellationBoundary, constellation_at_b1875};
/// // A made-up row, not a real boundary.
/// let rows = [ConstellationBoundary { ra_low: 0.0, ra_high: 1.0, dec_low: 0.0, abbreviation: *b"Aaa" }];
/// assert_eq!(constellation_at_b1875(0.5, 0.5, &rows), Ok(Some(*b"Aaa")));
/// ```
///
/// # See also
///
/// [`constellation_at`] takes a direction of any epoch.
///
/// # References
///
/// Method: `docs/methods/constellations.md#constellation_at_b1875`. Status: gap: the only named source (Roman 1987) was not read.
///
/// - Roman, N. G. (1987), title not given in the spec; not checked (lookup of a place in a constellation boundary table); not read: no one has read this work yet; locator: missing; read: none.
pub fn constellation_at_b1875(
    right_ascension: f64,
    declination: f64,
    boundaries: &[ConstellationBoundary],
) -> Result<Option<[u8; 3]>, Error> {
    check_finite("right_ascension", right_ascension)?;
    check_latitude("declination", declination)?;
    check_boundaries(boundaries)?;
    let right_ascension = wrap_tau(right_ascension);
    Ok(boundaries
        .iter()
        .find(|row| {
            declination >= row.dec_low
                && right_ascension >= row.ra_low
                && right_ascension < row.ra_high
        })
        .map(|row| row.abbreviation))
}

/// The label of the constellation of a direction in the mean equatorial frame of the epoch
/// `jd_tt`: the direction is precessed to B1875.0 with [`precess_equatorial`] (IAU 1976) and
/// looked up as in [`constellation_at_b1875`].
///
/// Citation: source: none (no external source text was read); locator: missing; read: none.
///
/// # Usage
///
/// Angles are radians; `jd_tt` is the TT Julian day of the mean equinox of the coordinates
/// (`2451545.0` for J2000.0 catalog places), within 365250 days of J2000.0. Proper motion,
/// nutation and aberration are not applied.
///
/// # Errors
///
/// [`Error::InvalidInput`], in this order: `"right_ascension"` not finite; `"declination"` not
/// finite or `|declination| > pi/2`; `"jd_tt"` outside the model range; `"boundaries"` as in
/// [`constellation_at_b1875`].
///
/// # Examples
///
/// ```
/// use ricemath_sky::constellations::{ConstellationBoundary, constellation_at};
/// // One made-up row for the whole sky, not a real boundary.
/// let rows = [ConstellationBoundary {
///     ra_low: 0.0,
///     ra_high: core::f64::consts::TAU,
///     dec_low: -core::f64::consts::FRAC_PI_2,
///     abbreviation: *b"Aaa",
/// }];
/// assert_eq!(constellation_at(1.0, 0.5, 2_451_545.0, &rows), Ok(Some(*b"Aaa")));
/// ```
///
/// # See also
///
/// [`precess_equatorial`].
///
/// # References
///
/// Method: `docs/methods/constellations.md#constellation_at`. Status: gap: the named sources (Roman 1987, Lieske et al. 1977) were not read.
///
/// - Roman, N. G. (1987), title not given in the spec; not checked (lookup of a place in a constellation boundary table); not read: no one has read this work yet; locator: missing; read: none.
/// - Lieske, J. H. et al. (1977), title not given in the spec; not checked (IAU 1976 precession and IAU 1980 obliquity); not read: no one has read this work yet; locator: missing; read: none.
pub fn constellation_at(
    right_ascension: f64,
    declination: f64,
    jd_tt: f64,
    boundaries: &[ConstellationBoundary],
) -> Result<Option<[u8; 3]>, Error> {
    check_finite("right_ascension", right_ascension)?;
    check_latitude("declination", declination)?;
    // The names of the arguments of `precess_equatorial` differ, so check the epoch here.
    crate::error::check_jd("jd_tt", jd_tt)?;
    let place = precess_equatorial(right_ascension, declination, jd_tt, JD_B1875)?;
    constellation_at_b1875(place.right_ascension, place.declination, boundaries)
}

#[rustfmt::skip]
#[path = "generated/constellations.rs"]
mod forms;
pub use forms::*;
