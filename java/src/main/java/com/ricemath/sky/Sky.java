package com.ricemath.sky;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** Astronomy functions over the stateless C library. Angles are radians; times are Julian days.
 * TT and UT1 are identified in argument names; delta T is seconds.
 * Moon and observer distances are km, Sun distances au, heights metres.
 * Each method owns a confined arena and releases it before returning.
 */
public final class Sky {
    private Sky() {}

    /** C type {@code rm_sky_equatorial}; units follow the enclosing class.
     *
     * @param rightAscension the C right_ascension field
     *
     * @param declination the C declination field
     */
    public record Equatorial(double rightAscension, double declination) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D);
        static Equatorial read(MemorySegment p) {
            return new Equatorial(p.get(Native.D, 0), p.get(Native.D, 8));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, rightAscension);
            p.set(Native.D, 8, declination);
        }
    }

    /** C type {@code rm_sky_horizontal}; units follow the enclosing class.
     *
     * @param azimuth the C azimuth field
     *
     * @param altitude the C altitude field
     */
    public record Horizontal(double azimuth, double altitude) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D);
        static Horizontal read(MemorySegment p) {
            return new Horizontal(p.get(Native.D, 0), p.get(Native.D, 8));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, azimuth);
            p.set(Native.D, 8, altitude);
        }
    }

    /** C type {@code rm_sky_nutation_values}; units follow the enclosing class.
     *
     * @param longitude the C longitude field
     *
     * @param obliquity the C obliquity field
     */
    public record Nutation(double longitude, double obliquity) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D);
        static Nutation read(MemorySegment p) {
            return new Nutation(p.get(Native.D, 0), p.get(Native.D, 8));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, longitude);
            p.set(Native.D, 8, obliquity);
        }
    }

    /** C type {@code rm_sky_calendar_date_values}; units follow the enclosing class.
     *
     * @param year the C year field
     *
     * @param month the C month field
     *
     * @param day the C day field
     */
    public record CalendarDate(int year, int month, double day) {
        static final MemoryLayout LAYOUT = Native.struct(Native.I, Native.I, Native.D);
        static CalendarDate read(MemorySegment p) {
            return new CalendarDate(p.get(Native.I, 0), p.get(Native.I, 4), p.get(Native.D, 8));
        }
        void write(MemorySegment p) {
            p.set(Native.I, 0, year);
            p.set(Native.I, 4, month);
            p.set(Native.D, 8, day);
        }
    }

    /** C type {@code rm_sky_sun_position_values}; units follow the enclosing class.
     *
     * @param trueLongitude the C true_longitude field
     *
     * @param apparentLongitude the C apparent_longitude field
     *
     * @param distance the C distance field
     *
     * @param rightAscension the C right_ascension field
     *
     * @param declination the C declination field
     */
    public record SunPosition(double trueLongitude, double apparentLongitude, double distance, double rightAscension, double declination) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D, Native.D, Native.D, Native.D);
        static SunPosition read(MemorySegment p) {
            return new SunPosition(p.get(Native.D, 0), p.get(Native.D, 8), p.get(Native.D, 16), p.get(Native.D, 24), p.get(Native.D, 32));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, trueLongitude);
            p.set(Native.D, 8, apparentLongitude);
            p.set(Native.D, 16, distance);
            p.set(Native.D, 24, rightAscension);
            p.set(Native.D, 32, declination);
        }
    }

    /** C type {@code rm_sky_moon_position_values}; units follow the enclosing class.
     *
     * @param longitude the C longitude field
     *
     * @param latitude the C latitude field
     *
     * @param distance the C distance field
     *
     * @param parallax the C parallax field
     *
     * @param apparentLongitude the C apparent_longitude field
     *
     * @param rightAscension the C right_ascension field
     *
     * @param declination the C declination field
     */
    public record MoonPosition(double longitude, double latitude, double distance, double parallax, double apparentLongitude, double rightAscension, double declination) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D, Native.D, Native.D, Native.D, Native.D, Native.D);
        static MoonPosition read(MemorySegment p) {
            return new MoonPosition(p.get(Native.D, 0), p.get(Native.D, 8), p.get(Native.D, 16), p.get(Native.D, 24), p.get(Native.D, 32), p.get(Native.D, 40), p.get(Native.D, 48));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, longitude);
            p.set(Native.D, 8, latitude);
            p.set(Native.D, 16, distance);
            p.set(Native.D, 24, parallax);
            p.set(Native.D, 32, apparentLongitude);
            p.set(Native.D, 40, rightAscension);
            p.set(Native.D, 48, declination);
        }
    }

    /** C type {@code rm_sky_observer_position}; units follow the enclosing class.
     *
     * @param rhoSin the C rho_sin field
     *
     * @param rhoCos the C rho_cos field
     */
    public record ObserverPosition(double rhoSin, double rhoCos) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D);
        static ObserverPosition read(MemorySegment p) {
            return new ObserverPosition(p.get(Native.D, 0), p.get(Native.D, 8));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, rhoSin);
            p.set(Native.D, 8, rhoCos);
        }
    }

    /** C type {@code rm_sky_moon_illumination_values}; units follow the enclosing class.
     *
     * @param elongation the C elongation field
     *
     * @param phaseAngle the C phase_angle field
     *
     * @param illuminatedFraction the C illuminated_fraction field
     */
    public record MoonIllumination(double elongation, double phaseAngle, double illuminatedFraction) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D, Native.D);
        static MoonIllumination read(MemorySegment p) {
            return new MoonIllumination(p.get(Native.D, 0), p.get(Native.D, 8), p.get(Native.D, 16));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, elongation);
            p.set(Native.D, 8, phaseAngle);
            p.set(Native.D, 16, illuminatedFraction);
        }
    }

    /** C type {@code rm_sky_moon_quarter}; units follow the enclosing class.
     *
     * @param quarter the C quarter field
     *
     * @param jdTt the C jd_tt field
     */
    public record MoonQuarter(int quarter, double jdTt) {
        static final MemoryLayout LAYOUT = Native.struct(Native.I, Native.D);
        static MoonQuarter read(MemorySegment p) {
            return new MoonQuarter(p.get(Native.I, 0), p.get(Native.D, 8));
        }
        void write(MemorySegment p) {
            p.set(Native.I, 0, quarter);
            p.set(Native.D, 8, jdTt);
        }
    }

    /** C type {@code rm_sky_body_state}; units follow the enclosing class.
     *
     * @param rightAscension the C right_ascension field
     *
     * @param declination the C declination field
     *
     * @param standardAltitude the C standard_altitude field
     */
    public record BodyState(double rightAscension, double declination, double standardAltitude) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D, Native.D);
        static BodyState read(MemorySegment p) {
            return new BodyState(p.get(Native.D, 0), p.get(Native.D, 8), p.get(Native.D, 16));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, rightAscension);
            p.set(Native.D, 8, declination);
            p.set(Native.D, 16, standardAltitude);
        }
    }

    /** C type {@code rm_sky_day_events}; units follow the enclosing class.
     *
     * @param rise the C rise field
     *
     * @param transit the C transit field
     *
     * @param set the C set field
     *
     * @param hasRise the C has_rise field
     *
     * @param hasTransit the C has_transit field
     *
     * @param hasSet the C has_set field
     */
    public record DayEvents(double rise, double transit, double set, int hasRise, int hasTransit, int hasSet) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D, Native.D, Native.I, Native.I, Native.I);
        static DayEvents read(MemorySegment p) {
            return new DayEvents(p.get(Native.D, 0), p.get(Native.D, 8), p.get(Native.D, 16), p.get(Native.I, 24), p.get(Native.I, 28), p.get(Native.I, 32));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, rise);
            p.set(Native.D, 8, transit);
            p.set(Native.D, 16, set);
            p.set(Native.I, 24, hasRise);
            p.set(Native.I, 28, hasTransit);
            p.set(Native.I, 32, hasSet);
        }
    }

    /** C type {@code rm_sky_ecliptic}; units follow the enclosing class.
     *
     * @param longitude the C longitude field
     *
     * @param latitude the C latitude field
     */
    public record Ecliptic(double longitude, double latitude) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D);
        static Ecliptic read(MemorySegment p) {
            return new Ecliptic(p.get(Native.D, 0), p.get(Native.D, 8));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, longitude);
            p.set(Native.D, 8, latitude);
        }
    }

    /** C type {@code rm_sky_hour_angle_declination}; units follow the enclosing class.
     *
     * @param hourAngle the C hour_angle field
     *
     * @param declination the C declination field
     */
    public record HourAngleDeclination(double hourAngle, double declination) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D);
        static HourAngleDeclination read(MemorySegment p) {
            return new HourAngleDeclination(p.get(Native.D, 0), p.get(Native.D, 8));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, hourAngle);
            p.set(Native.D, 8, declination);
        }
    }

    /** C type {@code rm_sky_galactic}; units follow the enclosing class.
     *
     * @param longitude the C longitude field
     *
     * @param latitude the C latitude field
     */
    public record Galactic(double longitude, double latitude) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D);
        static Galactic read(MemorySegment p) {
            return new Galactic(p.get(Native.D, 0), p.get(Native.D, 8));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, longitude);
            p.set(Native.D, 8, latitude);
        }
    }

    /** C type {@code rm_sky_sky_position}; units follow the enclosing class.
     *
     * @param rightAscension the C right_ascension field
     *
     * @param declination the C declination field
     *
     * @param distance the C distance field
     */
    public record SkyPosition(double rightAscension, double declination, double distance) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D, Native.D);
        static SkyPosition read(MemorySegment p) {
            return new SkyPosition(p.get(Native.D, 0), p.get(Native.D, 8), p.get(Native.D, 16));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, rightAscension);
            p.set(Native.D, 8, declination);
            p.set(Native.D, 16, distance);
        }
    }

    /** C type {@code rm_sky_apsis_event}; units follow the enclosing class.
     *
     * @param jdTt the C jd_tt field
     *
     * @param distance the C distance field
     */
    public record ApsisEvent(double jdTt, double distance) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D);
        static ApsisEvent read(MemorySegment p) {
            return new ApsisEvent(p.get(Native.D, 0), p.get(Native.D, 8));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, jdTt);
            p.set(Native.D, 8, distance);
        }
    }

    /** C type {@code rm_sky_constellation_boundary}; units follow the enclosing class.
     *
     * @param raLow the C ra_low field
     *
     * @param raHigh the C ra_high field
     *
     * @param decLow the C dec_low field
     *
     * @param abbreviation the C abbreviation field
     */
    public record ConstellationBoundary(double raLow, double raHigh, double decLow, String abbreviation) {
        static final MemoryLayout LAYOUT = Native.struct(Native.D, Native.D, Native.D, MemoryLayout.sequenceLayout(3, Native.B));
        static ConstellationBoundary read(MemorySegment p) {
            return new ConstellationBoundary(p.get(Native.D, 0), p.get(Native.D, 8), p.get(Native.D, 16), new String(p.asSlice(24, 3).toArray(Native.B), java.nio.charset.StandardCharsets.ISO_8859_1));
        }
        void write(MemorySegment p) {
            p.set(Native.D, 0, raLow);
            p.set(Native.D, 8, raHigh);
            p.set(Native.D, 16, decLow);
            if (abbreviation.length() != 3 || abbreviation.chars().anyMatch(c -> c > 255))
                throw new IllegalArgumentException("abbreviation must contain 3 bytes");
            for (int i = 0; i < 3; i++) p.set(Native.B, 24 + i, (byte) abbreviation.charAt(i));
        }
    }

    /** C type {@code rm_sky_constellation}; units follow the enclosing class.
     *
     * @param hasMatch the C has_match field
     *
     * @param abbreviation the C abbreviation field
     */
    public record Constellation(int hasMatch, String abbreviation) {
        static final MemoryLayout LAYOUT = Native.struct(Native.I, MemoryLayout.sequenceLayout(3, Native.B));
        static Constellation read(MemorySegment p) {
            return new Constellation(p.get(Native.I, 0), new String(p.asSlice(4, 3).toArray(Native.B), java.nio.charset.StandardCharsets.ISO_8859_1));
        }
        void write(MemorySegment p) {
            p.set(Native.I, 0, hasMatch);
            if (abbreviation.length() != 3 || abbreviation.chars().anyMatch(c -> c > 255))
                throw new IllegalArgumentException("abbreviation must contain 3 bytes");
            for (int i = 0; i < 3; i++) p.set(Native.B, 4 + i, (byte) abbreviation.charAt(i));
        }
    }

    /** C type {@code rm_sky_transit}; units follow the enclosing class.
     *
     * @param hasTransit the C has_transit field
     *
     * @param hasInterior the C has_interior field
     *
     * @param exteriorIngress the C exterior_ingress field
     *
     * @param interiorIngress the C interior_ingress field
     *
     * @param greatest the C greatest field
     *
     * @param interiorEgress the C interior_egress field
     *
     * @param exteriorEgress the C exterior_egress field
     *
     * @param minSeparation the C min_separation field
     */
    public record Transit(int hasTransit, int hasInterior, double exteriorIngress, double interiorIngress, double greatest, double interiorEgress, double exteriorEgress, double minSeparation) {
        static final MemoryLayout LAYOUT = Native.struct(Native.I, Native.I, Native.D, Native.D, Native.D, Native.D, Native.D, Native.D);
        static Transit read(MemorySegment p) {
            return new Transit(p.get(Native.I, 0), p.get(Native.I, 4), p.get(Native.D, 8), p.get(Native.D, 16), p.get(Native.D, 24), p.get(Native.D, 32), p.get(Native.D, 40), p.get(Native.D, 48));
        }
        void write(MemorySegment p) {
            p.set(Native.I, 0, hasTransit);
            p.set(Native.I, 4, hasInterior);
            p.set(Native.D, 8, exteriorIngress);
            p.set(Native.D, 16, interiorIngress);
            p.set(Native.D, 24, greatest);
            p.set(Native.D, 32, interiorEgress);
            p.set(Native.D, 40, exteriorEgress);
            p.set(Native.D, 48, minSeparation);
        }
    }

    /** C type {@code rm_sky_local_eclipse}; units follow the enclosing class.
     *
     * @param hasEclipse the C has_eclipse field
     *
     * @param hasSecondContact the C has_second_contact field
     *
     * @param hasThirdContact the C has_third_contact field
     *
     * @param kind the C kind field
     *
     * @param maximumJdTt the C maximum_jd_tt field
     *
     * @param maximumSunAltitude the C maximum_sun_altitude field
     *
     * @param magnitude the C magnitude field
     *
     * @param moonSunRatio the C moon_sun_ratio field
     *
     * @param firstContactJdTt the C first_contact_jd_tt field
     *
     * @param firstContactSunAltitude the C first_contact_sun_altitude field
     *
     * @param secondContactJdTt the C second_contact_jd_tt field
     *
     * @param secondContactSunAltitude the C second_contact_sun_altitude field
     *
     * @param thirdContactJdTt the C third_contact_jd_tt field
     *
     * @param thirdContactSunAltitude the C third_contact_sun_altitude field
     *
     * @param fourthContactJdTt the C fourth_contact_jd_tt field
     *
     * @param fourthContactSunAltitude the C fourth_contact_sun_altitude field
     */
    public record LocalEclipse(int hasEclipse, int hasSecondContact, int hasThirdContact, int kind, double maximumJdTt, double maximumSunAltitude, double magnitude, double moonSunRatio, double firstContactJdTt, double firstContactSunAltitude, double secondContactJdTt, double secondContactSunAltitude, double thirdContactJdTt, double thirdContactSunAltitude, double fourthContactJdTt, double fourthContactSunAltitude) {
        static final MemoryLayout LAYOUT = Native.struct(Native.I, Native.I, Native.I, Native.I, Native.D, Native.D, Native.D, Native.D, Native.D, Native.D, Native.D, Native.D, Native.D, Native.D, Native.D, Native.D);
        static LocalEclipse read(MemorySegment p) {
            return new LocalEclipse(p.get(Native.I, 0), p.get(Native.I, 4), p.get(Native.I, 8), p.get(Native.I, 12), p.get(Native.D, 16), p.get(Native.D, 24), p.get(Native.D, 32), p.get(Native.D, 40), p.get(Native.D, 48), p.get(Native.D, 56), p.get(Native.D, 64), p.get(Native.D, 72), p.get(Native.D, 80), p.get(Native.D, 88), p.get(Native.D, 96), p.get(Native.D, 104));
        }
        void write(MemorySegment p) {
            p.set(Native.I, 0, hasEclipse);
            p.set(Native.I, 4, hasSecondContact);
            p.set(Native.I, 8, hasThirdContact);
            p.set(Native.I, 12, kind);
            p.set(Native.D, 16, maximumJdTt);
            p.set(Native.D, 24, maximumSunAltitude);
            p.set(Native.D, 32, magnitude);
            p.set(Native.D, 40, moonSunRatio);
            p.set(Native.D, 48, firstContactJdTt);
            p.set(Native.D, 56, firstContactSunAltitude);
            p.set(Native.D, 64, secondContactJdTt);
            p.set(Native.D, 72, secondContactSunAltitude);
            p.set(Native.D, 80, thirdContactJdTt);
            p.set(Native.D, 88, thirdContactSunAltitude);
            p.set(Native.D, 96, fourthContactJdTt);
            p.set(Native.D, 104, fourthContactSunAltitude);
        }
    }

    /** C type {@code rm_sky_moon_apsis}; units follow the enclosing class.
     *
     * @param perigee the C perigee field
     *
     * @param jdTt the C jd_tt field
     *
     * @param distance the C distance field
     */
    public record MoonApsis(int perigee, double jdTt, double distance) {
        static final MemoryLayout LAYOUT = Native.struct(Native.I, Native.D, Native.D);
        static MoonApsis read(MemorySegment p) {
            return new MoonApsis(p.get(Native.I, 0), p.get(Native.D, 8), p.get(Native.D, 16));
        }
        void write(MemorySegment p) {
            p.set(Native.I, 0, perigee);
            p.set(Native.D, 8, jdTt);
            p.set(Native.D, 16, distance);
        }
    }

    /** C type {@code rm_sky_moon_node}; units follow the enclosing class.
     *
     * @param ascending the C ascending field
     *
     * @param jdTt the C jd_tt field
     */
    public record MoonNode(int ascending, double jdTt) {
        static final MemoryLayout LAYOUT = Native.struct(Native.I, Native.D);
        static MoonNode read(MemorySegment p) {
            return new MoonNode(p.get(Native.I, 0), p.get(Native.D, 8));
        }
        void write(MemorySegment p) {
            p.set(Native.I, 0, ascending);
            p.set(Native.D, 8, jdTt);
        }
    }

    /** C type {@code rm_sky_lunar_eclipse}; units follow the enclosing class.
     *
     * @param kind the C kind field
     *
     * @param jdTt the C jd_tt field
     *
     * @param separation the C separation field
     *
     * @param umbralMagnitude the C umbral_magnitude field
     *
     * @param penumbralMagnitude the C penumbral_magnitude field
     */
    public record LunarEclipse(int kind, double jdTt, double separation, double umbralMagnitude, double penumbralMagnitude) {
        static final MemoryLayout LAYOUT = Native.struct(Native.I, Native.D, Native.D, Native.D, Native.D);
        static LunarEclipse read(MemorySegment p) {
            return new LunarEclipse(p.get(Native.I, 0), p.get(Native.D, 8), p.get(Native.D, 16), p.get(Native.D, 24), p.get(Native.D, 32));
        }
        void write(MemorySegment p) {
            p.set(Native.I, 0, kind);
            p.set(Native.D, 8, jdTt);
            p.set(Native.D, 16, separation);
            p.set(Native.D, 24, umbralMagnitude);
            p.set(Native.D, 32, penumbralMagnitude);
        }
    }

    /** C type {@code rm_sky_solar_eclipse}; units follow the enclosing class.
     *
     * @param kind the C kind field
     *
     * @param jdTt the C jd_tt field
     *
     * @param axisDistance the C axis_distance field
     */
    public record SolarEclipse(int kind, double jdTt, double axisDistance) {
        static final MemoryLayout LAYOUT = Native.struct(Native.I, Native.D, Native.D);
        static SolarEclipse read(MemorySegment p) {
            return new SolarEclipse(p.get(Native.I, 0), p.get(Native.D, 8), p.get(Native.D, 16));
        }
        void write(MemorySegment p) {
            p.set(Native.I, 0, kind);
            p.set(Native.D, 8, jdTt);
            p.set(Native.D, 16, axisDistance);
        }
    }

    /** A synchronous body callback, called on the invoking thread. */
    @FunctionalInterface
    public interface Body {
        /** Evaluate at a TT Julian day.
     * @param jdTt TT Julian day
     * @return BodyState result */
        BodyState at(double jdTt);
    }

    /** A synchronous distance callback, called on the invoking thread. */
    @FunctionalInterface
    public interface Distance {
        /** Evaluate at a TT Julian day.
     * @param jdTt TT Julian day
     * @return double result */
        double at(double jdTt);
    }

    /** A synchronous position callback, called on the invoking thread. */
    @FunctionalInterface
    public interface Position {
        /** Evaluate at a TT Julian day.
     * @param jdTt TT Julian day
     * @return SkyPosition result */
        SkyPosition at(double jdTt);
    }

    /** Multiple scalar outputs.
     *
     * @param month the month output
     *
     * @param day the day output
     */
    public record Easter(int month, int day) {}

    /** Multiple scalar outputs.
     *
     * @param umbra the umbra output
     *
     * @param penumbra the penumbra output
     */
    public record ShadowRadii(double umbra, double penumbra) {}

    /** Call {@code rm_sky_calendar_date}.
     *
     * @param jd C input jd; units follow the enclosing class
     *
     * @return CalendarDate result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static CalendarDate calendarDate(double jd) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(CalendarDate.LAYOUT);
            int code = (int) Native.invoke("calendar_date", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jd, out, detail);
            Native.finish(code, detail);
            return CalendarDate.read(out);
        }
    }

    /** Call {@code rm_sky_delta_t}.
     *
     * @param year C input year; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double deltaT(double year) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("delta_t", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, year, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_tt_from_ut1}.
     *
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     *
     * @param deltaT C input deltaT; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double ttFromUt1(double jdUt1, double deltaT) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("tt_from_ut1", Native.I,
                new MemoryLayout[] {Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdUt1, deltaT, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_ut1_from_tt}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @param deltaT C input deltaT; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double ut1FromTt(double jdTt, double deltaT) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("ut1_from_tt", Native.I,
                new MemoryLayout[] {Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, deltaT, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_mean_obliquity}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double meanObliquity(double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("mean_obliquity", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_nutation}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return Nutation result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Nutation nutation(double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Nutation.LAYOUT);
            int code = (int) Native.invoke("nutation", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, out, detail);
            Native.finish(code, detail);
            return Nutation.read(out);
        }
    }

    /** Call {@code rm_sky_ecliptic_to_equatorial}.
     *
     * @param longitude C input longitude; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @param obliquity C input obliquity; units follow the enclosing class
     *
     * @return Equatorial result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Equatorial eclipticToEquatorial(double longitude, double latitude, double obliquity) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Equatorial.LAYOUT);
            int code = (int) Native.invoke("ecliptic_to_equatorial", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, longitude, latitude, obliquity, out, detail);
            Native.finish(code, detail);
            return Equatorial.read(out);
        }
    }

    /** Call {@code rm_sky_equatorial_to_horizontal}.
     *
     * @param hourAngle C input hourAngle; units follow the enclosing class
     *
     * @param declination C input declination; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @return Horizontal result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Horizontal equatorialToHorizontal(double hourAngle, double declination, double latitude) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Horizontal.LAYOUT);
            int code = (int) Native.invoke("equatorial_to_horizontal", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, hourAngle, declination, latitude, out, detail);
            Native.finish(code, detail);
            return Horizontal.read(out);
        }
    }

    /** Call {@code rm_sky_greenwich_mean_sidereal_time}.
     *
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double greenwichMeanSiderealTime(double jdUt1) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("greenwich_mean_sidereal_time", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdUt1, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_greenwich_apparent_sidereal_time}.
     *
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double greenwichApparentSiderealTime(double jdUt1, double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("greenwich_apparent_sidereal_time", Native.I,
                new MemoryLayout[] {Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdUt1, jdTt, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_angular_separation}.
     *
     * @param ra1 C input ra1; units follow the enclosing class
     *
     * @param dec1 C input dec1; units follow the enclosing class
     *
     * @param ra2 C input ra2; units follow the enclosing class
     *
     * @param dec2 C input dec2; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double angularSeparation(double ra1, double dec1, double ra2, double dec2) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("angular_separation", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, ra1, dec1, ra2, dec2, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_sun_position}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return SunPosition result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static SunPosition sunPosition(double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(SunPosition.LAYOUT);
            int code = (int) Native.invoke("sun_position", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, out, detail);
            Native.finish(code, detail);
            return SunPosition.read(out);
        }
    }

    /** Call {@code rm_sky_moon_position}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return MoonPosition result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static MoonPosition moonPosition(double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(MoonPosition.LAYOUT);
            int code = (int) Native.invoke("moon_position", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, out, detail);
            Native.finish(code, detail);
            return MoonPosition.read(out);
        }
    }

    /** Call {@code rm_sky_geocentric_observer}.
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @param heightM C input heightM; units follow the enclosing class
     *
     * @return ObserverPosition result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static ObserverPosition geocentricObserver(double latitude, double heightM) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(ObserverPosition.LAYOUT);
            int code = (int) Native.invoke("geocentric_observer", Native.I,
                new MemoryLayout[] {Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, latitude, heightM, out, detail);
            Native.finish(code, detail);
            return ObserverPosition.read(out);
        }
    }

    /** Call {@code rm_sky_topocentric_equatorial}.
     *
     * @param rightAscension C input rightAscension; units follow the enclosing class
     *
     * @param declination C input declination; units follow the enclosing class
     *
     * @param distanceKm C input distanceKm; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @param heightM C input heightM; units follow the enclosing class
     *
     * @param localSiderealTime C input localSiderealTime; units follow the enclosing class
     *
     * @return Equatorial result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Equatorial topocentricEquatorial(double rightAscension, double declination, double distanceKm, double latitude, double heightM, double localSiderealTime) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Equatorial.LAYOUT);
            int code = (int) Native.invoke("topocentric_equatorial", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rightAscension, declination, distanceKm, latitude, heightM, localSiderealTime, out, detail);
            Native.finish(code, detail);
            return Equatorial.read(out);
        }
    }

    /** Call {@code rm_sky_refraction_from_apparent}.
     *
     * @param altitude C input altitude; units follow the enclosing class
     *
     * @param pressureHpa C input pressureHpa; units follow the enclosing class
     *
     * @param temperatureC C input temperatureC; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double refractionFromApparent(double altitude, double pressureHpa, double temperatureC) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("refraction_from_apparent", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, altitude, pressureHpa, temperatureC, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_phase_angle}.
     *
     * @param elongation C input elongation; units follow the enclosing class
     *
     * @param sunDistanceKm C input sunDistanceKm; units follow the enclosing class
     *
     * @param moonDistanceKm C input moonDistanceKm; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double phaseAngle(double elongation, double sunDistanceKm, double moonDistanceKm) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("phase_angle", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, elongation, sunDistanceKm, moonDistanceKm, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_illuminated_fraction}.
     *
     * @param phaseAngle C input phaseAngle; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double illuminatedFraction(double phaseAngle) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("illuminated_fraction", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, phaseAngle, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_bright_limb_angle}.
     *
     * @param sunRightAscension C input sunRightAscension; units follow the enclosing class
     *
     * @param sunDeclination C input sunDeclination; units follow the enclosing class
     *
     * @param moonRightAscension C input moonRightAscension; units follow the enclosing class
     *
     * @param moonDeclination C input moonDeclination; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double brightLimbAngle(double sunRightAscension, double sunDeclination, double moonRightAscension, double moonDeclination) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("bright_limb_angle", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, sunRightAscension, sunDeclination, moonRightAscension, moonDeclination, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_moon_illumination}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return MoonIllumination result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static MoonIllumination moonIllumination(double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(MoonIllumination.LAYOUT);
            int code = (int) Native.invoke("moon_illumination", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, out, detail);
            Native.finish(code, detail);
            return MoonIllumination.read(out);
        }
    }

    /** Call {@code rm_sky_next_moon_quarter}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return MoonQuarter result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static MoonQuarter nextMoonQuarter(double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(MoonQuarter.LAYOUT);
            int code = (int) Native.invoke("next_moon_quarter", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, out, detail);
            Native.finish(code, detail);
            return MoonQuarter.read(out);
        }
    }

    /** Call {@code rm_sky_sun_rise_set}.
     *
     * @param jdUt1Start C input jdUt1Start; units follow the enclosing class
     *
     * @param deltaT C input deltaT; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @param longitude C input longitude; units follow the enclosing class
     *
     * @return DayEvents result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static DayEvents sunRiseSet(double jdUt1Start, double deltaT, double latitude, double longitude) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(DayEvents.LAYOUT);
            int code = (int) Native.invoke("sun_rise_set", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdUt1Start, deltaT, latitude, longitude, out, detail);
            Native.finish(code, detail);
            return DayEvents.read(out);
        }
    }

    /** Call {@code rm_sky_moon_rise_set}.
     *
     * @param jdUt1Start C input jdUt1Start; units follow the enclosing class
     *
     * @param deltaT C input deltaT; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @param longitude C input longitude; units follow the enclosing class
     *
     * @return DayEvents result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static DayEvents moonRiseSet(double jdUt1Start, double deltaT, double latitude, double longitude) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(DayEvents.LAYOUT);
            int code = (int) Native.invoke("moon_rise_set", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdUt1Start, deltaT, latitude, longitude, out, detail);
            Native.finish(code, detail);
            return DayEvents.read(out);
        }
    }

    /** Call {@code rm_sky_twilight}.
     *
     * @param jdUt1Start C input jdUt1Start; units follow the enclosing class
     *
     * @param deltaT C input deltaT; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @param longitude C input longitude; units follow the enclosing class
     *
     * @param kind C input kind; units follow the enclosing class
     *
     * @return DayEvents result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static DayEvents twilight(double jdUt1Start, double deltaT, double latitude, double longitude, int kind) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(DayEvents.LAYOUT);
            int code = (int) Native.invoke("twilight", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, Native.I, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdUt1Start, deltaT, latitude, longitude, kind, out, detail);
            Native.finish(code, detail);
            return DayEvents.read(out);
        }
    }

    /** Call {@code rm_sky_rise_transit_set}.
     *
     * @param jdUt1Start C input jdUt1Start; units follow the enclosing class
     *
     * @param deltaT C input deltaT; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @param longitude C input longitude; units follow the enclosing class
     *
     * @param body C input body; units follow the enclosing class
     *
     * @return DayEvents result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static DayEvents riseTransitSet(double jdUt1Start, double deltaT, double latitude, double longitude, Body body) {
        try (var arena = Arena.ofConfined()) {
            var bodyState = new Native.Callback(body::at, (value, p) -> ((BodyState) value).write(p), 24);
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(DayEvents.LAYOUT);
            int code = (int) Native.invoke("rise_transit_set", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdUt1Start, deltaT, latitude, longitude, bodyState.stub(arena), MemorySegment.NULL, out, detail);
            bodyState.rethrow();
            Native.finish(code, detail);
            return DayEvents.read(out);
        }
    }

    /** Call {@code rm_sky_constellation_at}.
     *
     * @param rightAscension C input rightAscension; units follow the enclosing class
     *
     * @param declination C input declination; units follow the enclosing class
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @param boundaries C input boundaries; units follow the enclosing class
     *
     * @return Constellation result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Constellation constellationAt(double rightAscension, double declination, double jdTt, ConstellationBoundary[] boundaries) {
        try (var arena = Arena.ofConfined()) {
            var table = arena.allocate(ConstellationBoundary.LAYOUT, Math.max(1, boundaries.length));
            for (int i = 0; i < boundaries.length; i++)
                boundaries[i].write(table.asSlice(i * ConstellationBoundary.LAYOUT.byteSize(), ConstellationBoundary.LAYOUT));
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Constellation.LAYOUT);
            int code = (int) Native.invoke("constellation_at", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, ValueLayout.ADDRESS, Native.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rightAscension, declination, jdTt, table, Native.count(boundaries.length), out, detail);
            Native.finish(code, detail);
            return Constellation.read(out);
        }
    }

    /** Call {@code rm_sky_constellation_at_b1875}.
     *
     * @param rightAscension C input rightAscension; units follow the enclosing class
     *
     * @param declination C input declination; units follow the enclosing class
     *
     * @param boundaries C input boundaries; units follow the enclosing class
     *
     * @return Constellation result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Constellation constellationAtB1875(double rightAscension, double declination, ConstellationBoundary[] boundaries) {
        try (var arena = Arena.ofConfined()) {
            var table = arena.allocate(ConstellationBoundary.LAYOUT, Math.max(1, boundaries.length));
            for (int i = 0; i < boundaries.length; i++)
                boundaries[i].write(table.asSlice(i * ConstellationBoundary.LAYOUT.byteSize(), ConstellationBoundary.LAYOUT));
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Constellation.LAYOUT);
            int code = (int) Native.invoke("constellation_at_b1875", Native.I,
                new MemoryLayout[] {Native.D, Native.D, ValueLayout.ADDRESS, Native.SIZE_T, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rightAscension, declination, table, Native.count(boundaries.length), out, detail);
            Native.finish(code, detail);
            return Constellation.read(out);
        }
    }

    /** Call {@code rm_sky_local_solar_eclipse}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @param deltaT C input deltaT; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @param longitude C input longitude; units follow the enclosing class
     *
     * @param heightM C input heightM; units follow the enclosing class
     *
     * @return LocalEclipse result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static LocalEclipse localSolarEclipse(double jdTt, double deltaT, double latitude, double longitude, double heightM) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(LocalEclipse.LAYOUT);
            int code = (int) Native.invoke("local_solar_eclipse", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, deltaT, latitude, longitude, heightM, out, detail);
            Native.finish(code, detail);
            return LocalEclipse.read(out);
        }
    }

    /** Call {@code rm_sky_next_apsis_kepler}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @param apsis C input apsis; units follow the enclosing class
     *
     * @param epochJdTt C input epochJdTt; units follow the enclosing class
     *
     * @param meanAnomaly C input meanAnomaly; units follow the enclosing class
     *
     * @param meanMotion C input meanMotion; units follow the enclosing class
     *
     * @param semiMajorAxis C input semiMajorAxis; units follow the enclosing class
     *
     * @param eccentricity C input eccentricity; units follow the enclosing class
     *
     * @return ApsisEvent result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static ApsisEvent nextApsisKepler(double jdTt, int apsis, double epochJdTt, double meanAnomaly, double meanMotion, double semiMajorAxis, double eccentricity) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(ApsisEvent.LAYOUT);
            int code = (int) Native.invoke("next_apsis_kepler", Native.I,
                new MemoryLayout[] {Native.D, Native.I, Native.D, Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, apsis, epochJdTt, meanAnomaly, meanMotion, semiMajorAxis, eccentricity, out, detail);
            Native.finish(code, detail);
            return ApsisEvent.read(out);
        }
    }

    /** Call {@code rm_sky_next_apsis_search}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @param apsis C input apsis; units follow the enclosing class
     *
     * @param stepDays C input stepDays; units follow the enclosing class
     *
     * @param distance C input distance; units follow the enclosing class
     *
     * @return ApsisEvent result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static ApsisEvent nextApsisSearch(double jdTt, int apsis, double stepDays, Distance distance) {
        try (var arena = Arena.ofConfined()) {
            var distanceState = new Native.Callback(distance::at, (value, p) -> p.set(Native.D, 0, (Double) value), 8);
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(ApsisEvent.LAYOUT);
            int code = (int) Native.invoke("next_apsis_search", Native.I,
                new MemoryLayout[] {Native.D, Native.I, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, apsis, stepDays, distanceState.stub(arena), MemorySegment.NULL, out, detail);
            distanceState.rethrow();
            Native.finish(code, detail);
            return ApsisEvent.read(out);
        }
    }

    /** Call {@code rm_sky_planet_transit_search}.
     *
     * @param jdTtStart C input jdTtStart; units follow the enclosing class
     *
     * @param jdTtEnd C input jdTtEnd; units follow the enclosing class
     *
     * @param sunRadiusKm C input sunRadiusKm; units follow the enclosing class
     *
     * @param planetRadiusKm C input planetRadiusKm; units follow the enclosing class
     *
     * @param sun C input sun; units follow the enclosing class
     *
     * @param planet C input planet; units follow the enclosing class
     *
     * @return Transit result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Transit planetTransitSearch(double jdTtStart, double jdTtEnd, double sunRadiusKm, double planetRadiusKm, Position sun, Position planet) {
        try (var arena = Arena.ofConfined()) {
            var sunState = new Native.Callback(sun::at, (value, p) -> ((SkyPosition) value).write(p), 24);
            var planetState = new Native.Callback(planet::at, (value, p) -> ((SkyPosition) value).write(p), 24);
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Transit.LAYOUT);
            int code = (int) Native.invoke("planet_transit_search", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTtStart, jdTtEnd, sunRadiusKm, planetRadiusKm, sunState.stub(arena), planetState.stub(arena), MemorySegment.NULL, out, detail);
            sunState.rethrow();
            planetState.rethrow();
            Native.finish(code, detail);
            return Transit.read(out);
        }
    }

    /** Call {@code rm_sky_julian_day}.
     *
     * @param year C input year; units follow the enclosing class
     *
     * @param month C input month; units follow the enclosing class
     *
     * @param day C input day; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double julianDay(int year, int month, double day) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("julian_day", Native.I,
                new MemoryLayout[] {Native.I, Native.I, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, year, month, day, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_day_of_year}.
     *
     * @param year C input year; units follow the enclosing class
     *
     * @param month C input month; units follow the enclosing class
     *
     * @param day C input day; units follow the enclosing class
     *
     * @return int result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static int dayOfYear(int year, int month, int day) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.I);
            int code = (int) Native.invoke("day_of_year", Native.I,
                new MemoryLayout[] {Native.I, Native.I, Native.I, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, year, month, day, out, detail);
            Native.finish(code, detail);
            return out.get(Native.I, 0);
        }
    }

    /** Call {@code rm_sky_gregorian_easter}.
     *
     * @param year C input year; units follow the enclosing class
     *
     * @return Easter result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Easter gregorianEaster(int year) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var month = arena.allocate(Native.I);
            var day = arena.allocate(Native.I);
            int code = (int) Native.invoke("gregorian_easter", Native.I,
                new MemoryLayout[] {Native.I, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, year, month, day, detail);
            Native.finish(code, detail);
            return new Easter(month.get(Native.I, 0), day.get(Native.I, 0));
        }
    }

    /** Call {@code rm_sky_day_of_week}.
     *
     * @param jd C input jd; units follow the enclosing class
     *
     * @return int result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static int dayOfWeek(double jd) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.I);
            int code = (int) Native.invoke("day_of_week", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jd, out, detail);
            Native.finish(code, detail);
            return out.get(Native.I, 0);
        }
    }

    /** Call {@code rm_sky_jd_from_unix}.
     *
     * @param seconds C input seconds; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double jdFromUnix(double seconds) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("jd_from_unix", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, seconds, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_moon_topocentric}.
     *
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     *
     * @param deltaT C input deltaT; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @param longitude C input longitude; units follow the enclosing class
     *
     * @param heightM C input heightM; units follow the enclosing class
     *
     * @return Equatorial result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Equatorial moonTopocentric(double jdUt1, double deltaT, double latitude, double longitude, double heightM) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Equatorial.LAYOUT);
            int code = (int) Native.invoke("moon_topocentric", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdUt1, deltaT, latitude, longitude, heightM, out, detail);
            Native.finish(code, detail);
            return Equatorial.read(out);
        }
    }

    /** Call {@code rm_sky_equation_of_time}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double equationOfTime(double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("equation_of_time", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_sun_hour_angle}.
     *
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     *
     * @param deltaT C input deltaT; units follow the enclosing class
     *
     * @param longitude C input longitude; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double sunHourAngle(double jdUt1, double deltaT, double longitude) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("sun_hour_angle", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdUt1, deltaT, longitude, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_sun_horizontal}.
     *
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     *
     * @param deltaT C input deltaT; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @param longitude C input longitude; units follow the enclosing class
     *
     * @return Horizontal result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Horizontal sunHorizontal(double jdUt1, double deltaT, double latitude, double longitude) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Horizontal.LAYOUT);
            int code = (int) Native.invoke("sun_horizontal", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdUt1, deltaT, latitude, longitude, out, detail);
            Native.finish(code, detail);
            return Horizontal.read(out);
        }
    }

    /** Call {@code rm_sky_next_moon_apsis}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return MoonApsis result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static MoonApsis nextMoonApsis(double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(MoonApsis.LAYOUT);
            int code = (int) Native.invoke("next_moon_apsis", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, out, detail);
            Native.finish(code, detail);
            return MoonApsis.read(out);
        }
    }

    /** Call {@code rm_sky_next_moon_node}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return MoonNode result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static MoonNode nextMoonNode(double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(MoonNode.LAYOUT);
            int code = (int) Native.invoke("next_moon_node", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, out, detail);
            Native.finish(code, detail);
            return MoonNode.read(out);
        }
    }

    /** Call {@code rm_sky_next_lunar_eclipse}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return LunarEclipse result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static LunarEclipse nextLunarEclipse(double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(LunarEclipse.LAYOUT);
            int code = (int) Native.invoke("next_lunar_eclipse", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, out, detail);
            Native.finish(code, detail);
            return LunarEclipse.read(out);
        }
    }

    /** Call {@code rm_sky_next_solar_eclipse}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return SolarEclipse result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static SolarEclipse nextSolarEclipse(double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(SolarEclipse.LAYOUT);
            int code = (int) Native.invoke("next_solar_eclipse", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, out, detail);
            Native.finish(code, detail);
            return SolarEclipse.read(out);
        }
    }

    /** Call {@code rm_sky_next_solar_longitude}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @param longitude C input longitude; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double nextSolarLongitude(double jdTt, double longitude) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("next_solar_longitude", Native.I,
                new MemoryLayout[] {Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, longitude, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_equinox_solstice}.
     *
     * @param year C input year; units follow the enclosing class
     *
     * @param k C input k; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double equinoxSolstice(int year, int k) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("equinox_solstice", Native.I,
                new MemoryLayout[] {Native.I, Native.I, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, year, k, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_lunar_shadow_radii}.
     *
     * @param jdTt C input jdTt; units follow the enclosing class
     *
     * @return ShadowRadii result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static ShadowRadii lunarShadowRadii(double jdTt) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var umbra = arena.allocate(Native.D);
            var penumbra = arena.allocate(Native.D);
            int code = (int) Native.invoke("lunar_shadow_radii", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdTt, umbra, penumbra, detail);
            Native.finish(code, detail);
            return new ShadowRadii(umbra.get(Native.D, 0), penumbra.get(Native.D, 0));
        }
    }

    /** Call {@code rm_sky_parallactic_angle}.
     *
     * @param hourAngle C input hourAngle; units follow the enclosing class
     *
     * @param declination C input declination; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double parallacticAngle(double hourAngle, double declination, double latitude) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("parallactic_angle", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, hourAngle, declination, latitude, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_unix_from_jd}.
     *
     * @param jd C input jd; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double unixFromJd(double jd) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("unix_from_jd", Native.I,
                new MemoryLayout[] {Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jd, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_moon_horizontal}.
     *
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     *
     * @param deltaT C input deltaT; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @param longitude C input longitude; units follow the enclosing class
     *
     * @param heightM C input heightM; units follow the enclosing class
     *
     * @return Horizontal result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Horizontal moonHorizontal(double jdUt1, double deltaT, double latitude, double longitude, double heightM) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Horizontal.LAYOUT);
            int code = (int) Native.invoke("moon_horizontal", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, jdUt1, deltaT, latitude, longitude, heightM, out, detail);
            Native.finish(code, detail);
            return Horizontal.read(out);
        }
    }

    /** Call {@code rm_sky_refraction_from_true}.
     *
     * @param altitude C input altitude; units follow the enclosing class
     *
     * @param pressureHpa C input pressureHpa; units follow the enclosing class
     *
     * @param temperatureC C input temperatureC; units follow the enclosing class
     *
     * @return double result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static double refractionFromTrue(double altitude, double pressureHpa, double temperatureC) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Native.D);
            int code = (int) Native.invoke("refraction_from_true", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, altitude, pressureHpa, temperatureC, out, detail);
            Native.finish(code, detail);
            return out.get(Native.D, 0);
        }
    }

    /** Call {@code rm_sky_equatorial_to_ecliptic}.
     *
     * @param rightAscension C input rightAscension; units follow the enclosing class
     *
     * @param declination C input declination; units follow the enclosing class
     *
     * @param obliquity C input obliquity; units follow the enclosing class
     *
     * @return Ecliptic result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Ecliptic equatorialToEcliptic(double rightAscension, double declination, double obliquity) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Ecliptic.LAYOUT);
            int code = (int) Native.invoke("equatorial_to_ecliptic", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rightAscension, declination, obliquity, out, detail);
            Native.finish(code, detail);
            return Ecliptic.read(out);
        }
    }

    /** Call {@code rm_sky_horizontal_to_equatorial}.
     *
     * @param azimuth C input azimuth; units follow the enclosing class
     *
     * @param altitude C input altitude; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @return HourAngleDeclination result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static HourAngleDeclination horizontalToEquatorial(double azimuth, double altitude, double latitude) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(HourAngleDeclination.LAYOUT);
            int code = (int) Native.invoke("horizontal_to_equatorial", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, azimuth, altitude, latitude, out, detail);
            Native.finish(code, detail);
            return HourAngleDeclination.read(out);
        }
    }

    /** Call {@code rm_sky_precess_equatorial}.
     *
     * @param rightAscension C input rightAscension; units follow the enclosing class
     *
     * @param declination C input declination; units follow the enclosing class
     *
     * @param jdTtFrom C input jdTtFrom; units follow the enclosing class
     *
     * @param jdTtTo C input jdTtTo; units follow the enclosing class
     *
     * @return Equatorial result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Equatorial precessEquatorial(double rightAscension, double declination, double jdTtFrom, double jdTtTo) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Equatorial.LAYOUT);
            int code = (int) Native.invoke("precess_equatorial", Native.I,
                new MemoryLayout[] {Native.D, Native.D, Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rightAscension, declination, jdTtFrom, jdTtTo, out, detail);
            Native.finish(code, detail);
            return Equatorial.read(out);
        }
    }

    /** Call {@code rm_sky_equatorial_to_galactic}.
     *
     * @param rightAscension C input rightAscension; units follow the enclosing class
     *
     * @param declination C input declination; units follow the enclosing class
     *
     * @return Galactic result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Galactic equatorialToGalactic(double rightAscension, double declination) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Galactic.LAYOUT);
            int code = (int) Native.invoke("equatorial_to_galactic", Native.I,
                new MemoryLayout[] {Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, rightAscension, declination, out, detail);
            Native.finish(code, detail);
            return Galactic.read(out);
        }
    }

    /** Call {@code rm_sky_galactic_to_equatorial}.
     *
     * @param longitude C input longitude; units follow the enclosing class
     *
     * @param latitude C input latitude; units follow the enclosing class
     *
     * @return Equatorial result copied into Java
     *
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    public static Equatorial galacticToEquatorial(double longitude, double latitude) {
        try (var arena = Arena.ofConfined()) {
            var detail = arena.allocate(208, 8);
            var out = arena.allocate(Equatorial.LAYOUT);
            int code = (int) Native.invoke("galactic_to_equatorial", Native.I,
                new MemoryLayout[] {Native.D, Native.D, ValueLayout.ADDRESS, ValueLayout.ADDRESS}, longitude, latitude, out, detail);
            Native.finish(code, detail);
            return Equatorial.read(out);
        }
    }

    /** Decode a diagnostic C code without exposing a status return.
     *
     * @param code diagnostic code
     * @return decoded error category */
    public static SkyException.Kind errorKind(int code) {
        int kind = (int) Native.invoke("error_kind", Native.I, new MemoryLayout[] {Native.I}, code);
        return SkyException.Kind.of(kind);
    }
    /** Get the C error category name.
     * @param code diagnostic code
     * @return category name */
    @SuppressWarnings("restricted") // Static NUL-terminated C string; read before returning.
    public static String errorKindName(int code) {
        var p = (MemorySegment) Native.invoke("error_kind_name", ValueLayout.ADDRESS, new MemoryLayout[] {Native.I}, code);
        return p.reinterpret(64).getString(0);
    }
    /** Get the native version.
     * @return version string */
    @SuppressWarnings("restricted") // Static NUL-terminated C string; read before returning.
    public static String version() {
        var p = (MemorySegment) Native.invoke("version", ValueLayout.ADDRESS, new MemoryLayout[0]);
        return p.reinterpret(64).getString(0);
    }

    /** Look up a direction using a flat boundary table.
     *
     * @param rightAscension right ascension in radians
     *
     * @param declination declination in radians
     *
     * @param jdTt TT Julian day
     *
     * @param boundaries rows of raLow, raHigh, decLow (radians), and a three-byte label packed as an integer
     *
     * @return matching label and presence flag
     */
    public static Constellation constellationAt(double rightAscension, double declination, double jdTt, double[] boundaries) {
        if (boundaries.length % 4 != 0) throw new IllegalArgumentException("boundary rows need four values");
        var rows = new ConstellationBoundary[boundaries.length / 4];
        for (int i = 0; i < rows.length; i++) {
            double value = boundaries[4 * i + 3];
            if (!(value >= 0 && value <= 16777215 && value == Math.rint(value)))
                throw new IllegalArgumentException("label must be an unsigned 24-bit integer");
            int label = (int) value;
            String text = new String(new char[] {(char) (label >> 16), (char) ((label >> 8) & 255), (char) (label & 255)});
            rows[i] = new ConstellationBoundary(boundaries[4 * i], boundaries[4 * i + 1], boundaries[4 * i + 2], text);
        }
        return constellationAt(rightAscension, declination, jdTt, rows);
    }

    /** Look up a direction using a flat boundary table.
     *
     * @param rightAscension right ascension in radians
     *
     * @param declination declination in radians
     *
     * @param boundaries rows of raLow, raHigh, decLow (radians), and a three-byte label packed as an integer
     *
     * @return matching label and presence flag
     */
    public static Constellation constellationAtB1875(double rightAscension, double declination, double[] boundaries) {
        if (boundaries.length % 4 != 0) throw new IllegalArgumentException("boundary rows need four values");
        var rows = new ConstellationBoundary[boundaries.length / 4];
        for (int i = 0; i < rows.length; i++) {
            double value = boundaries[4 * i + 3];
            if (!(value >= 0 && value <= 16777215 && value == Math.rint(value)))
                throw new IllegalArgumentException("label must be an unsigned 24-bit integer");
            int label = (int) value;
            String text = new String(new char[] {(char) (label >> 16), (char) ((label >> 8) & 255), (char) (label & 255)});
            rows[i] = new ConstellationBoundary(boundaries[4 * i], boundaries[4 * i + 1], boundaries[4 * i + 2], text);
        }
        return constellationAtB1875(rightAscension, declination, rows);
    }

}
