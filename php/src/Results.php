<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Sky;

/** Result of the C struct rm_sky_equatorial. */
final readonly class Equatorial
{
    public function __construct(
        public float $rightAscension,
        public float $declination,
    ) {
    }
}

/** Result of the C struct rm_sky_horizontal. */
final readonly class Horizontal
{
    public function __construct(
        public float $azimuth,
        public float $altitude,
    ) {
    }
}

/** Result of the C struct rm_sky_nutation_values. */
final readonly class NutationValues
{
    public function __construct(
        public float $longitude,
        public float $obliquity,
    ) {
    }
}

/** Result of the C struct rm_sky_calendar_date_values. */
final readonly class CalendarDateValues
{
    public function __construct(
        public int $year,
        public int $month,
        public float $day,
    ) {
    }
}

/** Result of the C struct rm_sky_sun_position_values. */
final readonly class SunPositionValues
{
    public function __construct(
        public float $trueLongitude,
        public float $apparentLongitude,
        public float $distance,
        public float $rightAscension,
        public float $declination,
    ) {
    }
}

/** Result of the C struct rm_sky_moon_position_values. */
final readonly class MoonPositionValues
{
    public function __construct(
        public float $longitude,
        public float $latitude,
        public float $distance,
        public float $parallax,
        public float $apparentLongitude,
        public float $rightAscension,
        public float $declination,
    ) {
    }
}

/** Result of the C struct rm_sky_observer_position. */
final readonly class ObserverPosition
{
    public function __construct(
        public float $rhoSin,
        public float $rhoCos,
    ) {
    }
}

/** Result of the C struct rm_sky_moon_illumination_values. */
final readonly class MoonIlluminationValues
{
    public function __construct(
        public float $elongation,
        public float $phaseAngle,
        public float $illuminatedFraction,
    ) {
    }
}

/** Result of the C struct rm_sky_moon_quarter. */
final readonly class MoonQuarter
{
    public function __construct(
        public int $quarter,
        public float $jdTt,
    ) {
    }
}

/** Result of the C struct rm_sky_body_state. */
final readonly class BodyState
{
    public function __construct(
        public float $rightAscension,
        public float $declination,
        public float $standardAltitude,
    ) {
    }
}

/** Result of the C struct rm_sky_day_events. */
final readonly class DayEvents
{
    public function __construct(
        public float $rise,
        public float $transit,
        public float $set,
        public int $hasRise,
        public int $hasTransit,
        public int $hasSet,
    ) {
    }
}

/** Result of the C struct rm_sky_ecliptic. */
final readonly class Ecliptic
{
    public function __construct(
        public float $longitude,
        public float $latitude,
    ) {
    }
}

/** Result of the C struct rm_sky_hour_angle_declination. */
final readonly class HourAngleDeclination
{
    public function __construct(
        public float $hourAngle,
        public float $declination,
    ) {
    }
}

/** Result of the C struct rm_sky_galactic. */
final readonly class Galactic
{
    public function __construct(
        public float $longitude,
        public float $latitude,
    ) {
    }
}

/** Result of the C struct rm_sky_sun_times_values. */
final readonly class SunTimesValues
{
    public function __construct(
        public float $sunrise,
        public float $noon,
        public float $sunset,
        public float $civilDawn,
        public float $civilDusk,
        public float $nauticalDawn,
        public float $nauticalDusk,
        public float $astronomicalDawn,
        public float $astronomicalDusk,
        public int $hasSunrise,
        public int $hasNoon,
        public int $hasSunset,
        public int $hasCivilDawn,
        public int $hasCivilDusk,
        public int $hasNauticalDawn,
        public int $hasNauticalDusk,
        public int $hasAstronomicalDawn,
        public int $hasAstronomicalDusk,
        public float $dayLength,
        public int $kind,
        public float $deltaT,
    ) {
    }
}

/** Result of the C struct rm_sky_sky_position. */
final readonly class SkyPosition
{
    public function __construct(
        public float $rightAscension,
        public float $declination,
        public float $distance,
    ) {
    }
}

/** Result of the C struct rm_sky_apsis_event. */
final readonly class ApsisEvent
{
    public function __construct(
        public float $jdTt,
        public float $distance,
    ) {
    }
}

/** Result of the C struct rm_sky_transit. */
final readonly class Transit
{
    public function __construct(
        public int $hasTransit,
        public int $hasInterior,
        public float $exteriorIngress,
        public float $interiorIngress,
        public float $greatest,
        public float $interiorEgress,
        public float $exteriorEgress,
        public float $minSeparation,
    ) {
    }
}

/** Result of the C struct rm_sky_local_eclipse. */
final readonly class LocalEclipse
{
    public function __construct(
        public int $hasEclipse,
        public int $hasSecondContact,
        public int $hasThirdContact,
        public int $kind,
        public float $maximumJdTt,
        public float $maximumSunAltitude,
        public float $magnitude,
        public float $moonSunRatio,
        public float $firstContactJdTt,
        public float $firstContactSunAltitude,
        public float $secondContactJdTt,
        public float $secondContactSunAltitude,
        public float $thirdContactJdTt,
        public float $thirdContactSunAltitude,
        public float $fourthContactJdTt,
        public float $fourthContactSunAltitude,
    ) {
    }
}

/** Result of the C struct rm_sky_moon_apsis. */
final readonly class MoonApsis
{
    public function __construct(
        public int $perigee,
        public float $jdTt,
        public float $distance,
    ) {
    }
}

/** Result of the C struct rm_sky_moon_node. */
final readonly class MoonNode
{
    public function __construct(
        public int $ascending,
        public float $jdTt,
    ) {
    }
}

/** Result of the C struct rm_sky_lunar_eclipse. */
final readonly class LunarEclipse
{
    public function __construct(
        public int $kind,
        public float $jdTt,
        public float $separation,
        public float $umbralMagnitude,
        public float $penumbralMagnitude,
    ) {
    }
}

/** Result of the C struct rm_sky_solar_eclipse. */
final readonly class SolarEclipse
{
    public function __construct(
        public int $kind,
        public float $jdTt,
        public float $axisDistance,
    ) {
    }
}

/** Result of the C struct rm_ratio. */
final readonly class RmRatio
{
    public function __construct(
        public float $num,
        public float $den,
    ) {
    }
}

/** Result of the C struct rm_sky_shadow_radii. */
final readonly class ShadowRadii
{
    public function __construct(
        public float $umbra,
        public float $penumbra,
    ) {
    }
}

/** Result of the C struct rm_sky_nutation_measured. */
final readonly class NutationMeasured
{
    public function __construct(
        public float $longitude,
        public float $obliquity,
    ) {
    }
}

/** Result of the C struct rm_sky_ecliptic_to_equatorial_measured. */
final readonly class EclipticToEquatorialMeasured
{
    public function __construct(
        public float $rightAscension,
        public float $declination,
    ) {
    }
}

/** Result of the C struct rm_sky_equatorial_to_horizontal_measured. */
final readonly class EquatorialToHorizontalMeasured
{
    public function __construct(
        public float $azimuth,
        public float $altitude,
    ) {
    }
}

/** Result of the C struct rm_sky_horizontal_to_equatorial_measured. */
final readonly class HorizontalToEquatorialMeasured
{
    public function __construct(
        public float $hourAngle,
        public float $declination,
    ) {
    }
}

/** Result of the C struct rm_sky_precess_equatorial_measured. */
final readonly class PrecessEquatorialMeasured
{
    public function __construct(
        public float $rightAscension,
        public float $declination,
    ) {
    }
}

/** Result of the C struct rm_sky_equatorial_to_ecliptic_measured. */
final readonly class EquatorialToEclipticMeasured
{
    public function __construct(
        public float $longitude,
        public float $latitude,
    ) {
    }
}

/** Result of the C struct rm_sky_equatorial_to_galactic_measured. */
final readonly class EquatorialToGalacticMeasured
{
    public function __construct(
        public float $longitude,
        public float $latitude,
    ) {
    }
}

/** Result of the C struct rm_sky_galactic_to_equatorial_measured. */
final readonly class GalacticToEquatorialMeasured
{
    public function __construct(
        public float $rightAscension,
        public float $declination,
    ) {
    }
}

/** Result of the C struct rm_sky_sun_position_measured. */
final readonly class SunPositionMeasured
{
    public function __construct(
        public float $trueLongitude,
        public float $apparentLongitude,
        public float $distance,
        public float $rightAscension,
        public float $declination,
    ) {
    }
}

/** Result of the C struct rm_sky_sun_horizontal_measured. */
final readonly class SunHorizontalMeasured
{
    public function __construct(
        public float $azimuth,
        public float $altitude,
    ) {
    }
}

/** Result of the C struct rm_sky_moon_position_measured. */
final readonly class MoonPositionMeasured
{
    public function __construct(
        public float $longitude,
        public float $latitude,
        public float $distance,
        public float $parallax,
        public float $apparentLongitude,
        public float $rightAscension,
        public float $declination,
    ) {
    }
}

/** Result of the C struct rm_sky_moon_topocentric_measured. */
final readonly class MoonTopocentricMeasured
{
    public function __construct(
        public float $rightAscension,
        public float $declination,
    ) {
    }
}

/** Result of the C struct rm_sky_moon_horizontal_measured. */
final readonly class MoonHorizontalMeasured
{
    public function __construct(
        public float $azimuth,
        public float $altitude,
    ) {
    }
}

/** Result of the C struct rm_sky_geocentric_observer_measured. */
final readonly class GeocentricObserverMeasured
{
    public function __construct(
        public float $rhoSin,
        public float $rhoCos,
    ) {
    }
}

/** Result of the C struct rm_sky_topocentric_equatorial_measured. */
final readonly class TopocentricEquatorialMeasured
{
    public function __construct(
        public float $rightAscension,
        public float $declination,
    ) {
    }
}

/** Result of the C struct rm_sky_moon_illumination_measured. */
final readonly class MoonIlluminationMeasured
{
    public function __construct(
        public float $elongation,
        public float $phaseAngle,
        public float $illuminatedFraction,
    ) {
    }
}

/** Result of the C struct rm_sky_lunar_shadow_radii_measured. */
final readonly class LunarShadowRadiiMeasured
{
    public function __construct(
        public float $umbra,
        public float $penumbra,
    ) {
    }
}

/** Result of a propagate call: values, standard deviations, notes and gradient. */
final readonly class Uncertain
{
    /**
     * @param list<float> $values one value for each output
     * @param list<float> $stdDevs one standard deviation for each output
     * @param list<int> $notes 0, or kind + 256 * (input position + 1)
     * @param list<list<float>>|null $gradient d output k / d input i, or null
     */
    public function __construct(
        public array $values,
        public array $stdDevs,
        public array $notes,
        public ?array $gradient,
    ) {
    }
}
