<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Sky;

/** Static wrappers of the C library functions. */
final class Sky
{
    private const OUT_SLOTS = 64;

    /** Call rm_sky_calendar_date of the C library. */
    public static function calendarDate(float $jd): CalendarDateValues
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_calendar_date_values');
        $code = $ffi->rm_sky_calendar_date($jd, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new CalendarDateValues($out->year, $out->month, $out->day);
    }

    /** Call rm_sky_delta_t of the C library. */
    public static function deltaT(float $year): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_delta_t($year, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_tt_from_ut1 of the C library. */
    public static function ttFromUt1(float $jdUt1, float $deltaT): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_tt_from_ut1($jdUt1, $deltaT, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_ut1_from_tt of the C library. */
    public static function ut1FromTt(float $jdTt, float $deltaT): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_ut1_from_tt($jdTt, $deltaT, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_mean_obliquity of the C library. */
    public static function meanObliquity(float $jdTt): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_mean_obliquity($jdTt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_nutation of the C library. */
    public static function nutation(float $jdTt): NutationValues
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_nutation_values');
        $code = $ffi->rm_sky_nutation($jdTt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new NutationValues($out->longitude, $out->obliquity);
    }

    /** Call rm_sky_ecliptic_to_equatorial of the C library. */
    public static function eclipticToEquatorial(float $longitude, float $latitude, float $obliquity): Equatorial
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_equatorial');
        $code = $ffi->rm_sky_ecliptic_to_equatorial($longitude, $latitude, $obliquity, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new Equatorial($out->right_ascension, $out->declination);
    }

    /** Call rm_sky_equatorial_to_horizontal of the C library. */
    public static function equatorialToHorizontal(float $hourAngle, float $declination, float $latitude): Horizontal
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_horizontal');
        $code = $ffi->rm_sky_equatorial_to_horizontal($hourAngle, $declination, $latitude, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new Horizontal($out->azimuth, $out->altitude);
    }

    /** Call rm_sky_greenwich_mean_sidereal_time of the C library. */
    public static function greenwichMeanSiderealTime(float $jdUt1): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_greenwich_mean_sidereal_time($jdUt1, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_greenwich_apparent_sidereal_time of the C library. */
    public static function greenwichApparentSiderealTime(float $jdUt1, float $jdTt): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_greenwich_apparent_sidereal_time($jdUt1, $jdTt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_angular_separation of the C library. */
    public static function angularSeparation(float $ra1, float $dec1, float $ra2, float $dec2): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_angular_separation($ra1, $dec1, $ra2, $dec2, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_sun_position of the C library. */
    public static function sunPosition(float $jdTt): SunPositionValues
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_sun_position_values');
        $code = $ffi->rm_sky_sun_position($jdTt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new SunPositionValues($out->true_longitude, $out->apparent_longitude, $out->distance, $out->right_ascension, $out->declination);
    }

    /** Call rm_sky_moon_position of the C library. */
    public static function moonPosition(float $jdTt): MoonPositionValues
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_moon_position_values');
        $code = $ffi->rm_sky_moon_position($jdTt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new MoonPositionValues($out->longitude, $out->latitude, $out->distance, $out->parallax, $out->apparent_longitude, $out->right_ascension, $out->declination);
    }

    /** Call rm_sky_geocentric_observer of the C library. */
    public static function geocentricObserver(float $latitude, float $heightM): ObserverPosition
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_observer_position');
        $code = $ffi->rm_sky_geocentric_observer($latitude, $heightM, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new ObserverPosition($out->rho_sin, $out->rho_cos);
    }

    /** Call rm_sky_topocentric_equatorial of the C library. */
    public static function topocentricEquatorial(float $rightAscension, float $declination, float $distanceKm, float $latitude, float $heightM, float $localSiderealTime): Equatorial
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_equatorial');
        $code = $ffi->rm_sky_topocentric_equatorial($rightAscension, $declination, $distanceKm, $latitude, $heightM, $localSiderealTime, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new Equatorial($out->right_ascension, $out->declination);
    }

    /** Call rm_sky_refraction_from_apparent of the C library. */
    public static function refractionFromApparent(float $altitude, float $pressureHpa, float $temperatureC): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_refraction_from_apparent($altitude, $pressureHpa, $temperatureC, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_phase_angle of the C library. */
    public static function phaseAngle(float $elongation, float $sunDistanceKm, float $moonDistanceKm): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_phase_angle($elongation, $sunDistanceKm, $moonDistanceKm, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_illuminated_fraction of the C library. */
    public static function illuminatedFraction(float $phaseAngle): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_illuminated_fraction($phaseAngle, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_bright_limb_angle of the C library. */
    public static function brightLimbAngle(float $sunRightAscension, float $sunDeclination, float $moonRightAscension, float $moonDeclination): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_bright_limb_angle($sunRightAscension, $sunDeclination, $moonRightAscension, $moonDeclination, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_moon_illumination of the C library. */
    public static function moonIllumination(float $jdTt): MoonIlluminationValues
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_moon_illumination_values');
        $code = $ffi->rm_sky_moon_illumination($jdTt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new MoonIlluminationValues($out->elongation, $out->phase_angle, $out->illuminated_fraction);
    }

    /** Call rm_sky_next_moon_quarter of the C library. */
    public static function nextMoonQuarter(float $jdTt): MoonQuarter
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_moon_quarter');
        $code = $ffi->rm_sky_next_moon_quarter($jdTt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new MoonQuarter($out->quarter, $out->jd_tt);
    }

    /** Call rm_sky_sun_rise_set of the C library. */
    public static function sunRiseSet(float $jdUt1Start, float $deltaT, float $latitude, float $longitude): DayEvents
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_day_events');
        $code = $ffi->rm_sky_sun_rise_set($jdUt1Start, $deltaT, $latitude, $longitude, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new DayEvents($out->rise, $out->transit, $out->set, $out->has_rise, $out->has_transit, $out->has_set);
    }

    /** Call rm_sky_moon_rise_set of the C library. */
    public static function moonRiseSet(float $jdUt1Start, float $deltaT, float $latitude, float $longitude): DayEvents
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_day_events');
        $code = $ffi->rm_sky_moon_rise_set($jdUt1Start, $deltaT, $latitude, $longitude, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new DayEvents($out->rise, $out->transit, $out->set, $out->has_rise, $out->has_transit, $out->has_set);
    }

    /** Call rm_sky_twilight of the C library. */
    public static function twilight(float $jdUt1Start, float $deltaT, float $latitude, float $longitude, int $kind): DayEvents
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_day_events');
        $code = $ffi->rm_sky_twilight($jdUt1Start, $deltaT, $latitude, $longitude, $kind, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new DayEvents($out->rise, $out->transit, $out->set, $out->has_rise, $out->has_transit, $out->has_set);
    }

    /** Call rm_sky_sun_times of the C library. */
    public static function sunTimes(int $year, int $month, int $day, float $utcOffsetHours, float $latitudeDeg, float $longitudeDeg): SunTimesValues
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_sun_times_values');
        $code = $ffi->rm_sky_sun_times($year, $month, $day, $utcOffsetHours, $latitudeDeg, $longitudeDeg, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new SunTimesValues($out->sunrise, $out->noon, $out->sunset, $out->civil_dawn, $out->civil_dusk, $out->nautical_dawn, $out->nautical_dusk, $out->astronomical_dawn, $out->astronomical_dusk, $out->has_sunrise, $out->has_noon, $out->has_sunset, $out->has_civil_dawn, $out->has_civil_dusk, $out->has_nautical_dawn, $out->has_nautical_dusk, $out->has_astronomical_dawn, $out->has_astronomical_dusk, $out->day_length, $out->kind, $out->delta_t);
    }

    /** Call rm_sky_local_solar_eclipse of the C library. */
    public static function localSolarEclipse(float $jdTt, float $deltaT, float $latitude, float $longitude, float $heightM): LocalEclipse
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_local_eclipse');
        $code = $ffi->rm_sky_local_solar_eclipse($jdTt, $deltaT, $latitude, $longitude, $heightM, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new LocalEclipse($out->has_eclipse, $out->has_second_contact, $out->has_third_contact, $out->kind, $out->maximum_jd_tt, $out->maximum_sun_altitude, $out->magnitude, $out->moon_sun_ratio, $out->first_contact_jd_tt, $out->first_contact_sun_altitude, $out->second_contact_jd_tt, $out->second_contact_sun_altitude, $out->third_contact_jd_tt, $out->third_contact_sun_altitude, $out->fourth_contact_jd_tt, $out->fourth_contact_sun_altitude);
    }

    /** Call rm_sky_next_apsis_kepler of the C library. */
    public static function nextApsisKepler(float $jdTt, int $apsis, float $epochJdTt, float $meanAnomaly, float $meanMotion, float $semiMajorAxis, float $eccentricity): ApsisEvent
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_apsis_event');
        $code = $ffi->rm_sky_next_apsis_kepler($jdTt, $apsis, $epochJdTt, $meanAnomaly, $meanMotion, $semiMajorAxis, $eccentricity, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new ApsisEvent($out->jd_tt, $out->distance);
    }

    /** Call rm_sky_julian_day of the C library. */
    public static function julianDay(int $year, int $month, float $day): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_julian_day($year, $month, $day, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_day_of_year of the C library. */
    public static function dayOfYear(int $year, int $month, int $day): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('uint32_t');
        $code = $ffi->rm_sky_day_of_year($year, $month, $day, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_gregorian_easter of the C library. */
    public static function gregorianEaster(int $year): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $month = $ffi->new('uint32_t');
        $day = $ffi->new('uint32_t');
        $code = $ffi->rm_sky_gregorian_easter($year, \FFI::addr($month), \FFI::addr($day), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return ['month' => $month->cdata, 'day' => $day->cdata];
    }

    /** Call rm_sky_day_of_week of the C library. */
    public static function dayOfWeek(float $jd): int
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('uint32_t');
        $code = $ffi->rm_sky_day_of_week($jd, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_jd_from_unix of the C library. */
    public static function jdFromUnix(float $seconds): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_jd_from_unix($seconds, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_moon_topocentric of the C library. */
    public static function moonTopocentric(float $jdUt1, float $deltaT, float $latitude, float $longitude, float $heightM): Equatorial
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_equatorial');
        $code = $ffi->rm_sky_moon_topocentric($jdUt1, $deltaT, $latitude, $longitude, $heightM, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new Equatorial($out->right_ascension, $out->declination);
    }

    /** Call rm_sky_equation_of_time of the C library. */
    public static function equationOfTime(float $jdTt): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_equation_of_time($jdTt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_sun_hour_angle of the C library. */
    public static function sunHourAngle(float $jdUt1, float $deltaT, float $longitude): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_sun_hour_angle($jdUt1, $deltaT, $longitude, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_sun_horizontal of the C library. */
    public static function sunHorizontal(float $jdUt1, float $deltaT, float $latitude, float $longitude): Horizontal
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_horizontal');
        $code = $ffi->rm_sky_sun_horizontal($jdUt1, $deltaT, $latitude, $longitude, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new Horizontal($out->azimuth, $out->altitude);
    }

    /** Call rm_sky_next_moon_apsis of the C library. */
    public static function nextMoonApsis(float $jdTt): MoonApsis
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_moon_apsis');
        $code = $ffi->rm_sky_next_moon_apsis($jdTt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new MoonApsis($out->perigee, $out->jd_tt, $out->distance);
    }

    /** Call rm_sky_next_moon_node of the C library. */
    public static function nextMoonNode(float $jdTt): MoonNode
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_moon_node');
        $code = $ffi->rm_sky_next_moon_node($jdTt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new MoonNode($out->ascending, $out->jd_tt);
    }

    /** Call rm_sky_next_lunar_eclipse of the C library. */
    public static function nextLunarEclipse(float $jdTt): LunarEclipse
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_lunar_eclipse');
        $code = $ffi->rm_sky_next_lunar_eclipse($jdTt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new LunarEclipse($out->kind, $out->jd_tt, $out->separation, $out->umbral_magnitude, $out->penumbral_magnitude);
    }

    /** Call rm_sky_next_solar_eclipse of the C library. */
    public static function nextSolarEclipse(float $jdTt): SolarEclipse
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_solar_eclipse');
        $code = $ffi->rm_sky_next_solar_eclipse($jdTt, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new SolarEclipse($out->kind, $out->jd_tt, $out->axis_distance);
    }

    /** Call rm_sky_next_solar_longitude of the C library. */
    public static function nextSolarLongitude(float $jdTt, float $longitude): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_next_solar_longitude($jdTt, $longitude, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_equinox_solstice of the C library. */
    public static function equinoxSolstice(int $year, int $k): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_equinox_solstice($year, $k, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_lunar_shadow_radii of the C library. */
    public static function lunarShadowRadii(float $jdTt): array
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $umbra = $ffi->new('double');
        $penumbra = $ffi->new('double');
        $code = $ffi->rm_sky_lunar_shadow_radii($jdTt, \FFI::addr($umbra), \FFI::addr($penumbra), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return ['umbra' => $umbra->cdata, 'penumbra' => $penumbra->cdata];
    }

    /** Call rm_sky_error_kind of the C library. */
    public static function errorKind(int $code): int
    {
        return Library::ffi()->rm_sky_error_kind($code);
    }

    /** Call rm_sky_error_kind_name of the C library. */
    public static function errorKindName(int $code): string
    {
        return Library::text(Library::ffi()->rm_sky_error_kind_name($code));
    }

    /** Call rm_sky_version of the C library. */
    public static function version(): string
    {
        return Library::text(Library::ffi()->rm_sky_version());
    }

    /** Call rm_sky_parallactic_angle of the C library. */
    public static function parallacticAngle(float $hourAngle, float $declination, float $latitude): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_parallactic_angle($hourAngle, $declination, $latitude, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_unix_from_jd of the C library. */
    public static function unixFromJd(float $jd): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_unix_from_jd($jd, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_moon_horizontal of the C library. */
    public static function moonHorizontal(float $jdUt1, float $deltaT, float $latitude, float $longitude, float $heightM): Horizontal
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_horizontal');
        $code = $ffi->rm_sky_moon_horizontal($jdUt1, $deltaT, $latitude, $longitude, $heightM, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new Horizontal($out->azimuth, $out->altitude);
    }

    /** Call rm_sky_refraction_from_true of the C library. */
    public static function refractionFromTrue(float $altitude, float $pressureHpa, float $temperatureC): float
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('double');
        $code = $ffi->rm_sky_refraction_from_true($altitude, $pressureHpa, $temperatureC, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return $out->cdata;
    }

    /** Call rm_sky_equatorial_to_ecliptic of the C library. */
    public static function equatorialToEcliptic(float $rightAscension, float $declination, float $obliquity): Ecliptic
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_ecliptic');
        $code = $ffi->rm_sky_equatorial_to_ecliptic($rightAscension, $declination, $obliquity, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new Ecliptic($out->longitude, $out->latitude);
    }

    /** Call rm_sky_horizontal_to_equatorial of the C library. */
    public static function horizontalToEquatorial(float $azimuth, float $altitude, float $latitude): HourAngleDeclination
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_hour_angle_declination');
        $code = $ffi->rm_sky_horizontal_to_equatorial($azimuth, $altitude, $latitude, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new HourAngleDeclination($out->hour_angle, $out->declination);
    }

    /** Call rm_sky_precess_equatorial of the C library. */
    public static function precessEquatorial(float $rightAscension, float $declination, float $jdTtFrom, float $jdTtTo): Equatorial
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_equatorial');
        $code = $ffi->rm_sky_precess_equatorial($rightAscension, $declination, $jdTtFrom, $jdTtTo, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new Equatorial($out->right_ascension, $out->declination);
    }

    /** Call rm_sky_equatorial_to_galactic of the C library. */
    public static function equatorialToGalactic(float $rightAscension, float $declination): Galactic
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_galactic');
        $code = $ffi->rm_sky_equatorial_to_galactic($rightAscension, $declination, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new Galactic($out->longitude, $out->latitude);
    }

    /** Call rm_sky_galactic_to_equatorial of the C library. */
    public static function galacticToEquatorial(float $longitude, float $latitude): Equatorial
    {
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $out = $ffi->new('rm_sky_equatorial');
        $code = $ffi->rm_sky_galactic_to_equatorial($longitude, $latitude, \FFI::addr($out), \FFI::addr($detail));
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        return new Equatorial($out->right_ascension, $out->declination);
    }

    /** Call rm_sky_note_text of the C library. */
    public static function noteText(int $note): string
    {
        return Library::text(Library::ffi()->rm_sky_note_text($note));
    }

    /** Call rm_sky_julian_day_propagate of the C library. */
    public static function julianDayPropagate(int $year, int $month, array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_julian_day_propagate', 'double', [$year, $month], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_julian_day_propagate_f32 of the C library. */
    public static function julianDayPropagateF32(int $year, int $month, array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_julian_day_propagate_f32', 'float', [$year, $month], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_delta_t_propagate of the C library. */
    public static function deltaTPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_delta_t_propagate', 'double', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_delta_t_propagate_f32 of the C library. */
    public static function deltaTPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_delta_t_propagate_f32', 'float', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_sun_position_propagate of the C library. */
    public static function sunPositionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_sun_position_propagate', 'double', [], [1, 5], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_sun_position_propagate_f32 of the C library. */
    public static function sunPositionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_sun_position_propagate_f32', 'float', [], [1, 5], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_moon_illumination_propagate of the C library. */
    public static function moonIlluminationPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_moon_illumination_propagate', 'double', [], [1, 3], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_moon_illumination_propagate_f32 of the C library. */
    public static function moonIlluminationPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_moon_illumination_propagate_f32', 'float', [], [1, 3], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_illuminated_fraction_propagate of the C library. */
    public static function illuminatedFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_illuminated_fraction_propagate', 'double', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_illuminated_fraction_propagate_f32 of the C library. */
    public static function illuminatedFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_illuminated_fraction_propagate_f32', 'float', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_angular_separation_propagate of the C library. */
    public static function angularSeparationPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_angular_separation_propagate', 'double', [], [4, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_angular_separation_propagate_f32 of the C library. */
    public static function angularSeparationPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_angular_separation_propagate_f32', 'float', [], [4, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_mean_obliquity_propagate of the C library. */
    public static function meanObliquityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_mean_obliquity_propagate', 'double', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_mean_obliquity_propagate_f32 of the C library. */
    public static function meanObliquityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_mean_obliquity_propagate_f32', 'float', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_nutation_propagate of the C library. */
    public static function nutationPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_nutation_propagate', 'double', [], [1, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_nutation_propagate_f32 of the C library. */
    public static function nutationPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_nutation_propagate_f32', 'float', [], [1, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_ecliptic_to_equatorial_propagate of the C library. */
    public static function eclipticToEquatorialPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_ecliptic_to_equatorial_propagate', 'double', [], [3, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_ecliptic_to_equatorial_propagate_f32 of the C library. */
    public static function eclipticToEquatorialPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_ecliptic_to_equatorial_propagate_f32', 'float', [], [3, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_equatorial_to_ecliptic_propagate of the C library. */
    public static function equatorialToEclipticPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_equatorial_to_ecliptic_propagate', 'double', [], [3, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_equatorial_to_ecliptic_propagate_f32 of the C library. */
    public static function equatorialToEclipticPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_equatorial_to_ecliptic_propagate_f32', 'float', [], [3, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_equatorial_to_horizontal_propagate of the C library. */
    public static function equatorialToHorizontalPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_equatorial_to_horizontal_propagate', 'double', [], [3, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_equatorial_to_horizontal_propagate_f32 of the C library. */
    public static function equatorialToHorizontalPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_equatorial_to_horizontal_propagate_f32', 'float', [], [3, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_horizontal_to_equatorial_propagate of the C library. */
    public static function horizontalToEquatorialPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_horizontal_to_equatorial_propagate', 'double', [], [3, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_horizontal_to_equatorial_propagate_f32 of the C library. */
    public static function horizontalToEquatorialPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_horizontal_to_equatorial_propagate_f32', 'float', [], [3, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_parallactic_angle_propagate of the C library. */
    public static function parallacticAnglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_parallactic_angle_propagate', 'double', [], [3, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_parallactic_angle_propagate_f32 of the C library. */
    public static function parallacticAnglePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_parallactic_angle_propagate_f32', 'float', [], [3, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_greenwich_mean_sidereal_time_propagate of the C library. */
    public static function greenwichMeanSiderealTimePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_greenwich_mean_sidereal_time_propagate', 'double', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_greenwich_mean_sidereal_time_propagate_f32 of the C library. */
    public static function greenwichMeanSiderealTimePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_greenwich_mean_sidereal_time_propagate_f32', 'float', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_greenwich_apparent_sidereal_time_propagate of the C library. */
    public static function greenwichApparentSiderealTimePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_greenwich_apparent_sidereal_time_propagate', 'double', [], [2, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_greenwich_apparent_sidereal_time_propagate_f32 of the C library. */
    public static function greenwichApparentSiderealTimePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_greenwich_apparent_sidereal_time_propagate_f32', 'float', [], [2, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_precess_equatorial_propagate of the C library. */
    public static function precessEquatorialPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_precess_equatorial_propagate', 'double', [], [4, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_precess_equatorial_propagate_f32 of the C library. */
    public static function precessEquatorialPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_precess_equatorial_propagate_f32', 'float', [], [4, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_equatorial_to_galactic_propagate of the C library. */
    public static function equatorialToGalacticPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_equatorial_to_galactic_propagate', 'double', [], [2, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_equatorial_to_galactic_propagate_f32 of the C library. */
    public static function equatorialToGalacticPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_equatorial_to_galactic_propagate_f32', 'float', [], [2, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_galactic_to_equatorial_propagate of the C library. */
    public static function galacticToEquatorialPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_galactic_to_equatorial_propagate', 'double', [], [2, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_galactic_to_equatorial_propagate_f32 of the C library. */
    public static function galacticToEquatorialPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_galactic_to_equatorial_propagate_f32', 'float', [], [2, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_phase_angle_propagate of the C library. */
    public static function phaseAnglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_phase_angle_propagate', 'double', [], [3, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_phase_angle_propagate_f32 of the C library. */
    public static function phaseAnglePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_phase_angle_propagate_f32', 'float', [], [3, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_bright_limb_angle_propagate of the C library. */
    public static function brightLimbAnglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_bright_limb_angle_propagate', 'double', [], [4, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_bright_limb_angle_propagate_f32 of the C library. */
    public static function brightLimbAnglePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_bright_limb_angle_propagate_f32', 'float', [], [4, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_moon_topocentric_propagate of the C library. */
    public static function moonTopocentricPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_moon_topocentric_propagate', 'double', [], [5, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_moon_topocentric_propagate_f32 of the C library. */
    public static function moonTopocentricPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_moon_topocentric_propagate_f32', 'float', [], [5, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_moon_horizontal_propagate of the C library. */
    public static function moonHorizontalPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_moon_horizontal_propagate', 'double', [], [5, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_moon_horizontal_propagate_f32 of the C library. */
    public static function moonHorizontalPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_moon_horizontal_propagate_f32', 'float', [], [5, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_geocentric_observer_propagate of the C library. */
    public static function geocentricObserverPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_geocentric_observer_propagate', 'double', [], [2, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_geocentric_observer_propagate_f32 of the C library. */
    public static function geocentricObserverPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_geocentric_observer_propagate_f32', 'float', [], [2, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_topocentric_equatorial_propagate of the C library. */
    public static function topocentricEquatorialPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_topocentric_equatorial_propagate', 'double', [], [6, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_topocentric_equatorial_propagate_f32 of the C library. */
    public static function topocentricEquatorialPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_topocentric_equatorial_propagate_f32', 'float', [], [6, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_refraction_from_apparent_propagate of the C library. */
    public static function refractionFromApparentPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_refraction_from_apparent_propagate', 'double', [], [3, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_refraction_from_apparent_propagate_f32 of the C library. */
    public static function refractionFromApparentPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_refraction_from_apparent_propagate_f32', 'float', [], [3, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_refraction_from_true_propagate of the C library. */
    public static function refractionFromTruePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_refraction_from_true_propagate', 'double', [], [3, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_refraction_from_true_propagate_f32 of the C library. */
    public static function refractionFromTruePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_refraction_from_true_propagate_f32', 'float', [], [3, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_equation_of_time_propagate of the C library. */
    public static function equationOfTimePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_equation_of_time_propagate', 'double', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_equation_of_time_propagate_f32 of the C library. */
    public static function equationOfTimePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_equation_of_time_propagate_f32', 'float', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_sun_hour_angle_propagate of the C library. */
    public static function sunHourAnglePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_sun_hour_angle_propagate', 'double', [], [3, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_sun_hour_angle_propagate_f32 of the C library. */
    public static function sunHourAnglePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_sun_hour_angle_propagate_f32', 'float', [], [3, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_sun_horizontal_propagate of the C library. */
    public static function sunHorizontalPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_sun_horizontal_propagate', 'double', [], [4, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_sun_horizontal_propagate_f32 of the C library. */
    public static function sunHorizontalPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_sun_horizontal_propagate_f32', 'float', [], [4, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_tt_from_ut1_propagate of the C library. */
    public static function ttFromUt1Propagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_tt_from_ut1_propagate', 'double', [], [2, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_tt_from_ut1_propagate_f32 of the C library. */
    public static function ttFromUt1PropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_tt_from_ut1_propagate_f32', 'float', [], [2, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_ut1_from_tt_propagate of the C library. */
    public static function ut1FromTtPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_ut1_from_tt_propagate', 'double', [], [2, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_ut1_from_tt_propagate_f32 of the C library. */
    public static function ut1FromTtPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_ut1_from_tt_propagate_f32', 'float', [], [2, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_jd_from_unix_propagate of the C library. */
    public static function jdFromUnixPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_jd_from_unix_propagate', 'double', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_jd_from_unix_propagate_f32 of the C library. */
    public static function jdFromUnixPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_jd_from_unix_propagate_f32', 'float', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_unix_from_jd_propagate of the C library. */
    public static function unixFromJdPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_unix_from_jd_propagate', 'double', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_unix_from_jd_propagate_f32 of the C library. */
    public static function unixFromJdPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_unix_from_jd_propagate_f32', 'float', [], [1, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_moon_position_propagate of the C library. */
    public static function moonPositionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_moon_position_propagate', 'double', [], [1, 7], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_moon_position_propagate_f32 of the C library. */
    public static function moonPositionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_moon_position_propagate_f32', 'float', [], [1, 7], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_lunar_shadow_radii_propagate of the C library. */
    public static function lunarShadowRadiiPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_lunar_shadow_radii_propagate', 'double', [], [1, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_lunar_shadow_radii_propagate_f32 of the C library. */
    public static function lunarShadowRadiiPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_lunar_shadow_radii_propagate_f32', 'float', [], [1, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_moon_quarter_propagate of the C library. */
    public static function nextMoonQuarterPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_moon_quarter_propagate', 'double', [], [1, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_moon_quarter_propagate_f32 of the C library. */
    public static function nextMoonQuarterPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_moon_quarter_propagate_f32', 'float', [], [1, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_moon_apsis_propagate of the C library. */
    public static function nextMoonApsisPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_moon_apsis_propagate', 'double', [], [1, 3], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_moon_apsis_propagate_f32 of the C library. */
    public static function nextMoonApsisPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_moon_apsis_propagate_f32', 'float', [], [1, 3], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_moon_node_propagate of the C library. */
    public static function nextMoonNodePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_moon_node_propagate', 'double', [], [1, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_moon_node_propagate_f32 of the C library. */
    public static function nextMoonNodePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_moon_node_propagate_f32', 'float', [], [1, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_lunar_eclipse_propagate of the C library. */
    public static function nextLunarEclipsePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_lunar_eclipse_propagate', 'double', [], [1, 5], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_lunar_eclipse_propagate_f32 of the C library. */
    public static function nextLunarEclipsePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_lunar_eclipse_propagate_f32', 'float', [], [1, 5], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_solar_eclipse_propagate of the C library. */
    public static function nextSolarEclipsePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_solar_eclipse_propagate', 'double', [], [1, 3], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_solar_eclipse_propagate_f32 of the C library. */
    public static function nextSolarEclipsePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_solar_eclipse_propagate_f32', 'float', [], [1, 3], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_solar_longitude_propagate of the C library. */
    public static function nextSolarLongitudePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_solar_longitude_propagate', 'double', [], [2, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_solar_longitude_propagate_f32 of the C library. */
    public static function nextSolarLongitudePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_solar_longitude_propagate_f32', 'float', [], [2, 1], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_apsis_kepler_propagate of the C library. */
    public static function nextApsisKeplerPropagate(int $apsis, array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_apsis_kepler_propagate', 'double', [$apsis], [6, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /** Call rm_sky_next_apsis_kepler_propagate_f32 of the C library. */
    public static function nextApsisKeplerPropagateF32(int $apsis, array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): Uncertain
    {
        return self::propagate('rm_sky_next_apsis_kepler_propagate_f32', 'float', [$apsis], [6, 2], [$values, $stdDevs, $corr], $gradient);
    }

    /**
     * Call a propagate function of the C library.
     *
     * @param list<int> $ints integer inputs in C order
     * @param array{int, int} $sizes number of inputs and number of outputs
     * @param array{array<int, float>, array<int, float>, array<int, float>|null} $arrays
     */
    private static function propagate(
        string $function,
        string $ctype,
        array $ints,
        array $sizes,
        array $arrays,
        bool $gradient,
    ): Uncertain {
        [$nIn, $nOut] = $sizes;
        [$values, $stdDevs, $corr] = $arrays;
        if (count($values) !== $nIn || count($stdDevs) !== $nIn) {
            $text = "Expected $nIn values and $nIn standard deviations.";
            throw new \InvalidArgumentException($text);
        }
        if ($corr !== null && count($corr) !== $nIn * $nIn) {
            $text = 'Expected a correlation list of ' . ($nIn * $nIn) . ' numbers.';
            throw new \InvalidArgumentException($text);
        }
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_sky_error_detail');
        $v = self::filled($ffi, $ctype, $values);
        $s = self::filled($ffi, $ctype, $stdDevs);
        $c = $corr === null ? null : self::filled($ffi, $ctype, $corr);
        $outValue = $ffi->new($ctype . '[' . self::OUT_SLOTS . ']');
        $outStd = $ffi->new($ctype . '[' . self::OUT_SLOTS . ']');
        $outNote = $ffi->new('int32_t[' . self::OUT_SLOTS . ']');
        $outGrad = $gradient ? $ffi->new($ctype . '[' . (self::OUT_SLOTS * $nIn) . ']') : null;
        $rest = [$v, $s, $c, $outValue, $outStd, $outNote, $outGrad, \FFI::addr($detail)];
        $code = $ffi->$function(...$ints, ...$rest);
        if ($code !== 0) {
            throw SkyException::fromDetail($code, $detail);
        }
        $out = ['v' => [], 's' => [], 'n' => [], 'g' => []];
        for ($k = 0; $k < $nOut; $k++) {
            $out['v'][] = (float) $outValue[$k];
            $out['s'][] = (float) $outStd[$k];
            $out['n'][] = (int) $outNote[$k];
            if ($outGrad !== null) {
                $row = [];
                for ($i = 0; $i < $nIn; $i++) {
                    $row[] = (float) $outGrad[$k * $nIn + $i];
                }
                $out['g'][] = $row;
            }
        }
        return new Uncertain($out['v'], $out['s'], $out['n'], $gradient ? $out['g'] : null);
    }

    /**
     * Make a C array from a PHP list.
     *
     * @param array<int, float> $list numbers
     */
    private static function filled(\FFI $ffi, string $ctype, array $list): \FFI\CData
    {
        $data = $ffi->new($ctype . '[' . count($list) . ']');
        foreach (array_values($list) as $i => $item) {
            $data[$i] = (float) $item;
        }
        return $data;
    }
}
