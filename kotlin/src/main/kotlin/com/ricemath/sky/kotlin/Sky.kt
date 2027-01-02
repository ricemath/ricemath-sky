// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources.
// Run: python3 -I tools/gen_kotlin.py

package com.ricemath.sky.kotlin

import com.ricemath.sky.Sky as JSky
import com.ricemath.sky.SkyException as JSkyException

/** The Java class of a measured value: a value with a standard deviation. */
typealias Measured = com.ricemath.sky.Measured

/** The result of a call with measured inputs. */
typealias MeasuredResult = com.ricemath.sky.MeasuredResult

/** The exception of a failed call. */
typealias SkyException = JSkyException

/** The Java type ApsisEvent. */
typealias ApsisEvent = JSky.ApsisEvent

/** The Java type BatchResult. */
typealias BatchResult = JSky.BatchResult

/** The Java type Body. */
typealias Body = JSky.Body

/** The Java type BodyState. */
typealias BodyState = JSky.BodyState

/** The Java type CalendarDate. */
typealias CalendarDate = JSky.CalendarDate

/** The Java type Constellation. */
typealias Constellation = JSky.Constellation

/** The Java type ConstellationBoundary. */
typealias ConstellationBoundary = JSky.ConstellationBoundary

/** The Java type DayEvents. */
typealias DayEvents = JSky.DayEvents

/** The Java type Distance. */
typealias Distance = JSky.Distance

/** The Java type Easter. */
typealias Easter = JSky.Easter

/** The Java type Ecliptic. */
typealias Ecliptic = JSky.Ecliptic

/** The Java type Equatorial. */
typealias Equatorial = JSky.Equatorial

/** The Java type Galactic. */
typealias Galactic = JSky.Galactic

/** The Java type Horizontal. */
typealias Horizontal = JSky.Horizontal

/** The Java type HourAngleDeclination. */
typealias HourAngleDeclination = JSky.HourAngleDeclination

/** The Java type LocalEclipse. */
typealias LocalEclipse = JSky.LocalEclipse

/** The Java type LunarEclipse. */
typealias LunarEclipse = JSky.LunarEclipse

/** The Java type MoonApsis. */
typealias MoonApsis = JSky.MoonApsis

/** The Java type MoonIllumination. */
typealias MoonIllumination = JSky.MoonIllumination

/** The Java type MoonNode. */
typealias MoonNode = JSky.MoonNode

/** The Java type MoonPosition. */
typealias MoonPosition = JSky.MoonPosition

/** The Java type MoonQuarter. */
typealias MoonQuarter = JSky.MoonQuarter

/** The Java type Nutation. */
typealias Nutation = JSky.Nutation

/** The Java type ObserverPosition. */
typealias ObserverPosition = JSky.ObserverPosition

/** The Java type Position. */
typealias Position = JSky.Position

/** The Java type ShadowRadii. */
typealias ShadowRadii = JSky.ShadowRadii

/** The Java type SkyPosition. */
typealias SkyPosition = JSky.SkyPosition

/** The Java type SolarEclipse. */
typealias SolarEclipse = JSky.SolarEclipse

/** The Java type SunPosition. */
typealias SunPosition = JSky.SunPosition

/** The Java type SunTimes. */
typealias SunTimes = JSky.SunTimes

/** The Java type Transit. */
typealias Transit = JSky.Transit

/** A measured value. A call with no standard deviation gives an exact value. */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)

/** The astronomy functions. Each call goes to the Java class of the same name. */
object Sky {
    /**
     * Call `rm_sky_calendar_date`.
     * @param jd C input jd; units follow the enclosing class
     * @return CalendarDate result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun calendarDate(jd: Double): CalendarDate = JSky.calendarDate(jd)

    /**
     * Call `rm_sky_delta_t`.
     * @param year C input year; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun deltaT(year: Double): Double = JSky.deltaT(year)

    /**
     * Call `rm_sky_tt_from_ut1`.
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     * @param deltaT C input deltaT; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun ttFromUt1(jdUt1: Double, deltaT: Double): Double = JSky.ttFromUt1(jdUt1, deltaT)

    /**
     * Call `rm_sky_ut1_from_tt`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @param deltaT C input deltaT; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun ut1FromTt(jdTt: Double, deltaT: Double): Double = JSky.ut1FromTt(jdTt, deltaT)

    /**
     * Call `rm_sky_mean_obliquity`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun meanObliquity(jdTt: Double): Double = JSky.meanObliquity(jdTt)

    /**
     * Call `rm_sky_nutation`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return Nutation result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun nutation(jdTt: Double): Nutation = JSky.nutation(jdTt)

    /**
     * Call `rm_sky_ecliptic_to_equatorial`.
     * @param longitude C input longitude; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @param obliquity C input obliquity; units follow the enclosing class
     * @return Equatorial result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun eclipticToEquatorial(longitude: Double, latitude: Double, obliquity: Double): Equatorial = JSky.eclipticToEquatorial(longitude, latitude, obliquity)

    /**
     * Call `rm_sky_equatorial_to_horizontal`.
     * @param hourAngle C input hourAngle; units follow the enclosing class
     * @param declination C input declination; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @return Horizontal result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun equatorialToHorizontal(hourAngle: Double, declination: Double, latitude: Double): Horizontal = JSky.equatorialToHorizontal(hourAngle, declination, latitude)

    /**
     * Call `rm_sky_greenwich_mean_sidereal_time`.
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun greenwichMeanSiderealTime(jdUt1: Double): Double = JSky.greenwichMeanSiderealTime(jdUt1)

    /**
     * Call `rm_sky_greenwich_apparent_sidereal_time`.
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun greenwichApparentSiderealTime(jdUt1: Double, jdTt: Double): Double = JSky.greenwichApparentSiderealTime(jdUt1, jdTt)

    /**
     * Call `rm_sky_angular_separation`.
     * @param ra1 C input ra1; units follow the enclosing class
     * @param dec1 C input dec1; units follow the enclosing class
     * @param ra2 C input ra2; units follow the enclosing class
     * @param dec2 C input dec2; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun angularSeparation(ra1: Double, dec1: Double, ra2: Double, dec2: Double): Double = JSky.angularSeparation(ra1, dec1, ra2, dec2)

    /**
     * Call `rm_sky_sun_position`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return SunPosition result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun sunPosition(jdTt: Double): SunPosition = JSky.sunPosition(jdTt)

    /**
     * Call `rm_sky_moon_position`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return MoonPosition result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun moonPosition(jdTt: Double): MoonPosition = JSky.moonPosition(jdTt)

    /**
     * Call `rm_sky_geocentric_observer`.
     * @param latitude C input latitude; units follow the enclosing class
     * @param heightM C input heightM; units follow the enclosing class
     * @return ObserverPosition result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun geocentricObserver(latitude: Double, heightM: Double): ObserverPosition = JSky.geocentricObserver(latitude, heightM)

    /**
     * Call `rm_sky_topocentric_equatorial`.
     * @param rightAscension C input rightAscension; units follow the enclosing class
     * @param declination C input declination; units follow the enclosing class
     * @param distanceKm C input distanceKm; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @param heightM C input heightM; units follow the enclosing class
     * @param localSiderealTime C input localSiderealTime; units follow the enclosing class
     * @return Equatorial result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun topocentricEquatorial(rightAscension: Double, declination: Double, distanceKm: Double, latitude: Double, heightM: Double, localSiderealTime: Double): Equatorial = JSky.topocentricEquatorial(rightAscension, declination, distanceKm, latitude, heightM, localSiderealTime)

    /**
     * Call `rm_sky_refraction_from_apparent`.
     * @param altitude C input altitude; units follow the enclosing class
     * @param pressureHpa C input pressureHpa; units follow the enclosing class
     * @param temperatureC C input temperatureC; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     * @param pressureHpa default 1010.0
     * @param temperatureC default 10.0
     */
    @JvmStatic fun refractionFromApparent(altitude: Double, pressureHpa: Double = 1010.0, temperatureC: Double = 10.0): Double = JSky.refractionFromApparent(altitude, pressureHpa, temperatureC)

    /**
     * Call `rm_sky_phase_angle`.
     * @param elongation C input elongation; units follow the enclosing class
     * @param sunDistanceKm C input sunDistanceKm; units follow the enclosing class
     * @param moonDistanceKm C input moonDistanceKm; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun phaseAngle(elongation: Double, sunDistanceKm: Double, moonDistanceKm: Double): Double = JSky.phaseAngle(elongation, sunDistanceKm, moonDistanceKm)

    /**
     * Call `rm_sky_illuminated_fraction`.
     * @param phaseAngle C input phaseAngle; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun illuminatedFraction(phaseAngle: Double): Double = JSky.illuminatedFraction(phaseAngle)

    /**
     * Call `rm_sky_bright_limb_angle`.
     * @param sunRightAscension C input sunRightAscension; units follow the enclosing class
     * @param sunDeclination C input sunDeclination; units follow the enclosing class
     * @param moonRightAscension C input moonRightAscension; units follow the enclosing class
     * @param moonDeclination C input moonDeclination; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun brightLimbAngle(sunRightAscension: Double, sunDeclination: Double, moonRightAscension: Double, moonDeclination: Double): Double = JSky.brightLimbAngle(sunRightAscension, sunDeclination, moonRightAscension, moonDeclination)

    /**
     * Call `rm_sky_moon_illumination`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return MoonIllumination result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun moonIllumination(jdTt: Double): MoonIllumination = JSky.moonIllumination(jdTt)

    /**
     * Call `rm_sky_next_moon_quarter`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return MoonQuarter result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun nextMoonQuarter(jdTt: Double): MoonQuarter = JSky.nextMoonQuarter(jdTt)

    /**
     * Call `rm_sky_sun_rise_set`.
     * @param jdUt1Start C input jdUt1Start; units follow the enclosing class
     * @param deltaT C input deltaT; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @param longitude C input longitude; units follow the enclosing class
     * @return DayEvents result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun sunRiseSet(jdUt1Start: Double, deltaT: Double, latitude: Double, longitude: Double): DayEvents = JSky.sunRiseSet(jdUt1Start, deltaT, latitude, longitude)

    /**
     * Call `rm_sky_moon_rise_set`.
     * @param jdUt1Start C input jdUt1Start; units follow the enclosing class
     * @param deltaT C input deltaT; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @param longitude C input longitude; units follow the enclosing class
     * @return DayEvents result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun moonRiseSet(jdUt1Start: Double, deltaT: Double, latitude: Double, longitude: Double): DayEvents = JSky.moonRiseSet(jdUt1Start, deltaT, latitude, longitude)

    /**
     * Call `rm_sky_twilight`.
     * @param jdUt1Start C input jdUt1Start; units follow the enclosing class
     * @param deltaT C input deltaT; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @param longitude C input longitude; units follow the enclosing class
     * @param kind C input kind; units follow the enclosing class
     * @return DayEvents result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     * @param kind default 0
     */
    @JvmStatic fun twilight(jdUt1Start: Double, deltaT: Double, latitude: Double, longitude: Double, kind: Int = 0): DayEvents = JSky.twilight(jdUt1Start, deltaT, latitude, longitude, kind)

    /**
     * Call `rm_sky_sun_times`.
     * @param year C input year; units follow the enclosing class
     * @param month C input month; units follow the enclosing class
     * @param day C input day; units follow the enclosing class
     * @param utcOffsetHours C input utcOffsetHours; units follow the enclosing class
     * @param latitudeDeg C input latitudeDeg; units follow the enclosing class
     * @param longitudeDeg C input longitudeDeg; units follow the enclosing class
     * @return SunTimes result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun sunTimes(year: Int, month: Int, day: Int, utcOffsetHours: Double, latitudeDeg: Double, longitudeDeg: Double): SunTimes = JSky.sunTimes(year, month, day, utcOffsetHours, latitudeDeg, longitudeDeg)

    /**
     * Call `rm_sky_rise_transit_set`.
     * @param jdUt1Start C input jdUt1Start; units follow the enclosing class
     * @param deltaT C input deltaT; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @param longitude C input longitude; units follow the enclosing class
     * @param body C input body; units follow the enclosing class
     * @return DayEvents result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun riseTransitSet(jdUt1Start: Double, deltaT: Double, latitude: Double, longitude: Double, body: Body): DayEvents = JSky.riseTransitSet(jdUt1Start, deltaT, latitude, longitude, body)

    /**
     * Call `rm_sky_constellation_at`.
     * @param rightAscension C input rightAscension; units follow the enclosing class
     * @param declination C input declination; units follow the enclosing class
     * @param jdTt C input jdTt; units follow the enclosing class
     * @param boundaries C input boundaries; units follow the enclosing class
     * @return Constellation result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun constellationAt(rightAscension: Double, declination: Double, jdTt: Double, boundaries: Array<ConstellationBoundary>): Constellation = JSky.constellationAt(rightAscension, declination, jdTt, boundaries)

    /**
     * Call `rm_sky_constellation_at_b1875`.
     * @param rightAscension C input rightAscension; units follow the enclosing class
     * @param declination C input declination; units follow the enclosing class
     * @param boundaries C input boundaries; units follow the enclosing class
     * @return Constellation result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun constellationAtB1875(rightAscension: Double, declination: Double, boundaries: Array<ConstellationBoundary>): Constellation = JSky.constellationAtB1875(rightAscension, declination, boundaries)

    /**
     * Call `rm_sky_local_solar_eclipse`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @param deltaT C input deltaT; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @param longitude C input longitude; units follow the enclosing class
     * @param heightM C input heightM; units follow the enclosing class
     * @return LocalEclipse result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun localSolarEclipse(jdTt: Double, deltaT: Double, latitude: Double, longitude: Double, heightM: Double): LocalEclipse = JSky.localSolarEclipse(jdTt, deltaT, latitude, longitude, heightM)

    /**
     * Call `rm_sky_next_apsis_kepler`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @param apsis C input apsis; units follow the enclosing class
     * @param epochJdTt C input epochJdTt; units follow the enclosing class
     * @param meanAnomaly C input meanAnomaly; units follow the enclosing class
     * @param meanMotion C input meanMotion; units follow the enclosing class
     * @param semiMajorAxis C input semiMajorAxis; units follow the enclosing class
     * @param eccentricity C input eccentricity; units follow the enclosing class
     * @return ApsisEvent result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun nextApsisKepler(jdTt: Double, apsis: Int, epochJdTt: Double, meanAnomaly: Double, meanMotion: Double, semiMajorAxis: Double, eccentricity: Double): ApsisEvent = JSky.nextApsisKepler(jdTt, apsis, epochJdTt, meanAnomaly, meanMotion, semiMajorAxis, eccentricity)

    /**
     * Call `rm_sky_next_apsis_search`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @param apsis C input apsis; units follow the enclosing class
     * @param stepDays C input stepDays; units follow the enclosing class
     * @param distance C input distance; units follow the enclosing class
     * @return ApsisEvent result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun nextApsisSearch(jdTt: Double, apsis: Int, stepDays: Double, distance: Distance): ApsisEvent = JSky.nextApsisSearch(jdTt, apsis, stepDays, distance)

    /**
     * Call `rm_sky_planet_transit_search`.
     * @param jdTtStart C input jdTtStart; units follow the enclosing class
     * @param jdTtEnd C input jdTtEnd; units follow the enclosing class
     * @param sunRadiusKm C input sunRadiusKm; units follow the enclosing class
     * @param planetRadiusKm C input planetRadiusKm; units follow the enclosing class
     * @param sun C input sun; units follow the enclosing class
     * @param planet C input planet; units follow the enclosing class
     * @return Transit result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun planetTransitSearch(jdTtStart: Double, jdTtEnd: Double, sunRadiusKm: Double, planetRadiusKm: Double, sun: Position, planet: Position): Transit = JSky.planetTransitSearch(jdTtStart, jdTtEnd, sunRadiusKm, planetRadiusKm, sun, planet)

    /**
     * Call `rm_sky_julian_day`.
     * @param year C input year; units follow the enclosing class
     * @param month C input month; units follow the enclosing class
     * @param day C input day; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun julianDay(year: Int, month: Int, day: Double): Double = JSky.julianDay(year, month, day)

    /**
     * Call `rm_sky_day_of_year`.
     * @param year C input year; units follow the enclosing class
     * @param month C input month; units follow the enclosing class
     * @param day C input day; units follow the enclosing class
     * @return int result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun dayOfYear(year: Int, month: Int, day: Int): Int = JSky.dayOfYear(year, month, day)

    /**
     * Call `rm_sky_gregorian_easter`.
     * @param year C input year; units follow the enclosing class
     * @return Easter result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun gregorianEaster(year: Int): Easter = JSky.gregorianEaster(year)

    /**
     * Call `rm_sky_day_of_week`.
     * @param jd C input jd; units follow the enclosing class
     * @return int result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun dayOfWeek(jd: Double): Int = JSky.dayOfWeek(jd)

    /**
     * Call `rm_sky_jd_from_unix`.
     * @param seconds C input seconds; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun jdFromUnix(seconds: Double): Double = JSky.jdFromUnix(seconds)

    /**
     * Call `rm_sky_moon_topocentric`.
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     * @param deltaT C input deltaT; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @param longitude C input longitude; units follow the enclosing class
     * @param heightM C input heightM; units follow the enclosing class
     * @return Equatorial result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun moonTopocentric(jdUt1: Double, deltaT: Double, latitude: Double, longitude: Double, heightM: Double): Equatorial = JSky.moonTopocentric(jdUt1, deltaT, latitude, longitude, heightM)

    /**
     * Call `rm_sky_equation_of_time`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun equationOfTime(jdTt: Double): Double = JSky.equationOfTime(jdTt)

    /**
     * Call `rm_sky_sun_hour_angle`.
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     * @param deltaT C input deltaT; units follow the enclosing class
     * @param longitude C input longitude; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun sunHourAngle(jdUt1: Double, deltaT: Double, longitude: Double): Double = JSky.sunHourAngle(jdUt1, deltaT, longitude)

    /**
     * Call `rm_sky_sun_horizontal`.
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     * @param deltaT C input deltaT; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @param longitude C input longitude; units follow the enclosing class
     * @return Horizontal result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun sunHorizontal(jdUt1: Double, deltaT: Double, latitude: Double, longitude: Double): Horizontal = JSky.sunHorizontal(jdUt1, deltaT, latitude, longitude)

    /**
     * Call `rm_sky_next_moon_apsis`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return MoonApsis result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun nextMoonApsis(jdTt: Double): MoonApsis = JSky.nextMoonApsis(jdTt)

    /**
     * Call `rm_sky_next_moon_node`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return MoonNode result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun nextMoonNode(jdTt: Double): MoonNode = JSky.nextMoonNode(jdTt)

    /**
     * Call `rm_sky_next_lunar_eclipse`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return LunarEclipse result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun nextLunarEclipse(jdTt: Double): LunarEclipse = JSky.nextLunarEclipse(jdTt)

    /**
     * Call `rm_sky_next_solar_eclipse`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return SolarEclipse result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun nextSolarEclipse(jdTt: Double): SolarEclipse = JSky.nextSolarEclipse(jdTt)

    /**
     * Call `rm_sky_next_solar_longitude`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @param longitude C input longitude; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun nextSolarLongitude(jdTt: Double, longitude: Double): Double = JSky.nextSolarLongitude(jdTt, longitude)

    /**
     * Call `rm_sky_equinox_solstice`.
     * @param year C input year; units follow the enclosing class
     * @param k C input k; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun equinoxSolstice(year: Int, k: Int): Double = JSky.equinoxSolstice(year, k)

    /**
     * Call `rm_sky_lunar_shadow_radii`.
     * @param jdTt C input jdTt; units follow the enclosing class
     * @return ShadowRadii result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun lunarShadowRadii(jdTt: Double): ShadowRadii = JSky.lunarShadowRadii(jdTt)

    /**
     * Call `rm_sky_parallactic_angle`.
     * @param hourAngle C input hourAngle; units follow the enclosing class
     * @param declination C input declination; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun parallacticAngle(hourAngle: Double, declination: Double, latitude: Double): Double = JSky.parallacticAngle(hourAngle, declination, latitude)

    /**
     * Call `rm_sky_unix_from_jd`.
     * @param jd C input jd; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun unixFromJd(jd: Double): Double = JSky.unixFromJd(jd)

    /**
     * Call `rm_sky_moon_horizontal`.
     * @param jdUt1 C input jdUt1; units follow the enclosing class
     * @param deltaT C input deltaT; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @param longitude C input longitude; units follow the enclosing class
     * @param heightM C input heightM; units follow the enclosing class
     * @return Horizontal result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun moonHorizontal(jdUt1: Double, deltaT: Double, latitude: Double, longitude: Double, heightM: Double): Horizontal = JSky.moonHorizontal(jdUt1, deltaT, latitude, longitude, heightM)

    /**
     * Call `rm_sky_refraction_from_true`.
     * @param altitude C input altitude; units follow the enclosing class
     * @param pressureHpa C input pressureHpa; units follow the enclosing class
     * @param temperatureC C input temperatureC; units follow the enclosing class
     * @return double result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     * @param pressureHpa default 1010.0
     * @param temperatureC default 10.0
     */
    @JvmStatic fun refractionFromTrue(altitude: Double, pressureHpa: Double = 1010.0, temperatureC: Double = 10.0): Double = JSky.refractionFromTrue(altitude, pressureHpa, temperatureC)

    /**
     * Call `rm_sky_equatorial_to_ecliptic`.
     * @param rightAscension C input rightAscension; units follow the enclosing class
     * @param declination C input declination; units follow the enclosing class
     * @param obliquity C input obliquity; units follow the enclosing class
     * @return Ecliptic result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun equatorialToEcliptic(rightAscension: Double, declination: Double, obliquity: Double): Ecliptic = JSky.equatorialToEcliptic(rightAscension, declination, obliquity)

    /**
     * Call `rm_sky_horizontal_to_equatorial`.
     * @param azimuth C input azimuth; units follow the enclosing class
     * @param altitude C input altitude; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @return HourAngleDeclination result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun horizontalToEquatorial(azimuth: Double, altitude: Double, latitude: Double): HourAngleDeclination = JSky.horizontalToEquatorial(azimuth, altitude, latitude)

    /**
     * Call `rm_sky_precess_equatorial`.
     * @param rightAscension C input rightAscension; units follow the enclosing class
     * @param declination C input declination; units follow the enclosing class
     * @param jdTtFrom C input jdTtFrom; units follow the enclosing class
     * @param jdTtTo C input jdTtTo; units follow the enclosing class
     * @return Equatorial result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun precessEquatorial(rightAscension: Double, declination: Double, jdTtFrom: Double, jdTtTo: Double): Equatorial = JSky.precessEquatorial(rightAscension, declination, jdTtFrom, jdTtTo)

    /**
     * Call `rm_sky_equatorial_to_galactic`.
     * @param rightAscension C input rightAscension; units follow the enclosing class
     * @param declination C input declination; units follow the enclosing class
     * @return Galactic result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun equatorialToGalactic(rightAscension: Double, declination: Double): Galactic = JSky.equatorialToGalactic(rightAscension, declination)

    /**
     * Call `rm_sky_galactic_to_equatorial`.
     * @param longitude C input longitude; units follow the enclosing class
     * @param latitude C input latitude; units follow the enclosing class
     * @return Equatorial result copied into Java
     * @throws SkyException if the C library rejects an input or cannot find an answer
     */
    @JvmStatic fun galacticToEquatorial(longitude: Double, latitude: Double): Equatorial = JSky.galacticToEquatorial(longitude, latitude)

    /**
     * Call `rm_sky_julian_day_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param year integer input
     * @param month integer input
     * @param day measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun julianDay(year: Int, month: Int, day: Measured): MeasuredResult = JSky.julianDay(year, month, day)

    /**
     * Call `rm_sky_sun_position_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun sunPosition(jdTt: Measured): MeasuredResult = JSky.sunPosition(jdTt)

    /**
     * Call `rm_sky_moon_illumination_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun moonIllumination(jdTt: Measured): MeasuredResult = JSky.moonIllumination(jdTt)

    /**
     * Call `rm_sky_illuminated_fraction_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param phaseAngle measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun illuminatedFraction(phaseAngle: Measured): MeasuredResult = JSky.illuminatedFraction(phaseAngle)

    /**
     * Call `rm_sky_angular_separation_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param ra1 measured input
     * @param dec1 measured input
     * @param ra2 measured input
     * @param dec2 measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun angularSeparation(ra1: Measured, dec1: Measured, ra2: Measured, dec2: Measured): MeasuredResult = JSky.angularSeparation(ra1, dec1, ra2, dec2)

    /**
     * Call `rm_sky_delta_t_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param year measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun deltaT(year: Measured): MeasuredResult = JSky.deltaT(year)

    /**
     * Call `rm_sky_mean_obliquity_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun meanObliquity(jdTt: Measured): MeasuredResult = JSky.meanObliquity(jdTt)

    /**
     * Call `rm_sky_nutation_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun nutation(jdTt: Measured): MeasuredResult = JSky.nutation(jdTt)

    /**
     * Call `rm_sky_ecliptic_to_equatorial_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param longitude measured input
     * @param latitude measured input
     * @param obliquity measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun eclipticToEquatorial(longitude: Measured, latitude: Measured, obliquity: Measured): MeasuredResult = JSky.eclipticToEquatorial(longitude, latitude, obliquity)

    /**
     * Call `rm_sky_equatorial_to_ecliptic_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param rightAscension measured input
     * @param declination measured input
     * @param obliquity measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun equatorialToEcliptic(rightAscension: Measured, declination: Measured, obliquity: Measured): MeasuredResult = JSky.equatorialToEcliptic(rightAscension, declination, obliquity)

    /**
     * Call `rm_sky_equatorial_to_horizontal_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param hourAngle measured input
     * @param declination measured input
     * @param latitude measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun equatorialToHorizontal(hourAngle: Measured, declination: Measured, latitude: Measured): MeasuredResult = JSky.equatorialToHorizontal(hourAngle, declination, latitude)

    /**
     * Call `rm_sky_horizontal_to_equatorial_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param azimuth measured input
     * @param altitude measured input
     * @param latitude measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun horizontalToEquatorial(azimuth: Measured, altitude: Measured, latitude: Measured): MeasuredResult = JSky.horizontalToEquatorial(azimuth, altitude, latitude)

    /**
     * Call `rm_sky_parallactic_angle_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param hourAngle measured input
     * @param declination measured input
     * @param latitude measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun parallacticAngle(hourAngle: Measured, declination: Measured, latitude: Measured): MeasuredResult = JSky.parallacticAngle(hourAngle, declination, latitude)

    /**
     * Call `rm_sky_greenwich_mean_sidereal_time_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdUt1 measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun greenwichMeanSiderealTime(jdUt1: Measured): MeasuredResult = JSky.greenwichMeanSiderealTime(jdUt1)

    /**
     * Call `rm_sky_greenwich_apparent_sidereal_time_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdUt1 measured input
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun greenwichApparentSiderealTime(jdUt1: Measured, jdTt: Measured): MeasuredResult = JSky.greenwichApparentSiderealTime(jdUt1, jdTt)

    /**
     * Call `rm_sky_precess_equatorial_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param rightAscension measured input
     * @param declination measured input
     * @param jdTtFrom measured input
     * @param jdTtTo measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun precessEquatorial(rightAscension: Measured, declination: Measured, jdTtFrom: Measured, jdTtTo: Measured): MeasuredResult = JSky.precessEquatorial(rightAscension, declination, jdTtFrom, jdTtTo)

    /**
     * Call `rm_sky_equatorial_to_galactic_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param rightAscension measured input
     * @param declination measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun equatorialToGalactic(rightAscension: Measured, declination: Measured): MeasuredResult = JSky.equatorialToGalactic(rightAscension, declination)

    /**
     * Call `rm_sky_galactic_to_equatorial_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param longitude measured input
     * @param latitude measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun galacticToEquatorial(longitude: Measured, latitude: Measured): MeasuredResult = JSky.galacticToEquatorial(longitude, latitude)

    /**
     * Call `rm_sky_phase_angle_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param elongation measured input
     * @param sunDistanceKm measured input
     * @param moonDistanceKm measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun phaseAngle(elongation: Measured, sunDistanceKm: Measured, moonDistanceKm: Measured): MeasuredResult = JSky.phaseAngle(elongation, sunDistanceKm, moonDistanceKm)

    /**
     * Call `rm_sky_bright_limb_angle_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param sunRightAscension measured input
     * @param sunDeclination measured input
     * @param moonRightAscension measured input
     * @param moonDeclination measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun brightLimbAngle(sunRightAscension: Measured, sunDeclination: Measured, moonRightAscension: Measured, moonDeclination: Measured): MeasuredResult = JSky.brightLimbAngle(sunRightAscension, sunDeclination, moonRightAscension, moonDeclination)

    /**
     * Call `rm_sky_moon_topocentric_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdUt1 measured input
     * @param deltaT measured input
     * @param latitude measured input
     * @param longitude measured input
     * @param heightM measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun moonTopocentric(jdUt1: Measured, deltaT: Measured, latitude: Measured, longitude: Measured, heightM: Measured): MeasuredResult = JSky.moonTopocentric(jdUt1, deltaT, latitude, longitude, heightM)

    /**
     * Call `rm_sky_moon_horizontal_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdUt1 measured input
     * @param deltaT measured input
     * @param latitude measured input
     * @param longitude measured input
     * @param heightM measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun moonHorizontal(jdUt1: Measured, deltaT: Measured, latitude: Measured, longitude: Measured, heightM: Measured): MeasuredResult = JSky.moonHorizontal(jdUt1, deltaT, latitude, longitude, heightM)

    /**
     * Call `rm_sky_geocentric_observer_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param latitude measured input
     * @param heightM measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun geocentricObserver(latitude: Measured, heightM: Measured): MeasuredResult = JSky.geocentricObserver(latitude, heightM)

    /**
     * Call `rm_sky_topocentric_equatorial_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param rightAscension measured input
     * @param declination measured input
     * @param distanceKm measured input
     * @param latitude measured input
     * @param heightM measured input
     * @param localSiderealTime measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun topocentricEquatorial(rightAscension: Measured, declination: Measured, distanceKm: Measured, latitude: Measured, heightM: Measured, localSiderealTime: Measured): MeasuredResult = JSky.topocentricEquatorial(rightAscension, declination, distanceKm, latitude, heightM, localSiderealTime)

    /**
     * Call `rm_sky_refraction_from_apparent_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param altitude measured input
     * @param pressureHpa measured input
     * @param temperatureC measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun refractionFromApparent(altitude: Measured, pressureHpa: Measured, temperatureC: Measured): MeasuredResult = JSky.refractionFromApparent(altitude, pressureHpa, temperatureC)

    /**
     * Call `rm_sky_refraction_from_true_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param altitude measured input
     * @param pressureHpa measured input
     * @param temperatureC measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun refractionFromTrue(altitude: Measured, pressureHpa: Measured, temperatureC: Measured): MeasuredResult = JSky.refractionFromTrue(altitude, pressureHpa, temperatureC)

    /**
     * Call `rm_sky_equation_of_time_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun equationOfTime(jdTt: Measured): MeasuredResult = JSky.equationOfTime(jdTt)

    /**
     * Call `rm_sky_sun_hour_angle_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdUt1 measured input
     * @param deltaT measured input
     * @param longitude measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun sunHourAngle(jdUt1: Measured, deltaT: Measured, longitude: Measured): MeasuredResult = JSky.sunHourAngle(jdUt1, deltaT, longitude)

    /**
     * Call `rm_sky_sun_horizontal_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdUt1 measured input
     * @param deltaT measured input
     * @param latitude measured input
     * @param longitude measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun sunHorizontal(jdUt1: Measured, deltaT: Measured, latitude: Measured, longitude: Measured): MeasuredResult = JSky.sunHorizontal(jdUt1, deltaT, latitude, longitude)

    /**
     * Call `rm_sky_tt_from_ut1_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdUt1 measured input
     * @param deltaT measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun ttFromUt1(jdUt1: Measured, deltaT: Measured): MeasuredResult = JSky.ttFromUt1(jdUt1, deltaT)

    /**
     * Call `rm_sky_ut1_from_tt_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @param deltaT measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun ut1FromTt(jdTt: Measured, deltaT: Measured): MeasuredResult = JSky.ut1FromTt(jdTt, deltaT)

    /**
     * Call `rm_sky_jd_from_unix_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param seconds measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun jdFromUnix(seconds: Measured): MeasuredResult = JSky.jdFromUnix(seconds)

    /**
     * Call `rm_sky_unix_from_jd_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jd measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun unixFromJd(jd: Measured): MeasuredResult = JSky.unixFromJd(jd)

    /**
     * Call `rm_sky_moon_position_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun moonPosition(jdTt: Measured): MeasuredResult = JSky.moonPosition(jdTt)

    /**
     * Call `rm_sky_lunar_shadow_radii_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun lunarShadowRadii(jdTt: Measured): MeasuredResult = JSky.lunarShadowRadii(jdTt)

    /**
     * Call `rm_sky_next_moon_quarter_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun nextMoonQuarter(jdTt: Measured): MeasuredResult = JSky.nextMoonQuarter(jdTt)

    /**
     * Call `rm_sky_next_moon_apsis_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun nextMoonApsis(jdTt: Measured): MeasuredResult = JSky.nextMoonApsis(jdTt)

    /**
     * Call `rm_sky_next_moon_node_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun nextMoonNode(jdTt: Measured): MeasuredResult = JSky.nextMoonNode(jdTt)

    /**
     * Call `rm_sky_next_lunar_eclipse_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun nextLunarEclipse(jdTt: Measured): MeasuredResult = JSky.nextLunarEclipse(jdTt)

    /**
     * Call `rm_sky_next_solar_eclipse_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun nextSolarEclipse(jdTt: Measured): MeasuredResult = JSky.nextSolarEclipse(jdTt)

    /**
     * Call `rm_sky_next_solar_longitude_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @param longitude measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun nextSolarLongitude(jdTt: Measured, longitude: Measured): MeasuredResult = JSky.nextSolarLongitude(jdTt, longitude)

    /**
     * Call `rm_sky_next_apsis_kepler_propagate` with measured inputs; the value has the
     * same bits as the plain call.
     * @param jdTt measured input
     * @param apsis integer input
     * @param epochJdTt measured input
     * @param meanAnomaly measured input
     * @param meanMotion measured input
     * @param semiMajorAxis measured input
     * @param eccentricity measured input
     * @return value, standard deviation and gradient of each output, with warnings
     * @throws SkyException if an input is outside its range or no output is left
     */
    @JvmStatic fun nextApsisKepler(jdTt: Measured, apsis: Int, epochJdTt: Measured, meanAnomaly: Measured, meanMotion: Measured, semiMajorAxis: Measured, eccentricity: Measured): MeasuredResult = JSky.nextApsisKepler(jdTt, apsis, epochJdTt, meanAnomaly, meanMotion, semiMajorAxis, eccentricity)

    /**
     * Decode a diagnostic C code without exposing a status return.
     * @param code diagnostic code
     * @return decoded error category
     */
    @JvmStatic fun errorKind(code: Int): JSkyException.Kind = JSky.errorKind(code)

    /**
     * Get the C error category name.
     * @param code diagnostic code
     * @return category name
     */
    @JvmStatic fun errorKindName(code: Int): String = JSky.errorKindName(code)

    /**
     * Get the native version.
     * @return version string
     */
    @JvmStatic fun version(): String = JSky.version()

    /**
     * Look up a direction using a flat boundary table.
     * @param rightAscension right ascension in radians
     * @param declination declination in radians
     * @param jdTt TT Julian day
     * @param boundaries rows of raLow, raHigh, decLow (radians), and a three-byte label packed as an integer
     * @return matching label and presence flag
     */
    @JvmStatic fun constellationAt(rightAscension: Double, declination: Double, jdTt: Double, boundaries: DoubleArray): Constellation = JSky.constellationAt(rightAscension, declination, jdTt, boundaries)

    /**
     * Look up a direction using a flat boundary table.
     * @param rightAscension right ascension in radians
     * @param declination declination in radians
     * @param boundaries rows of raLow, raHigh, decLow (radians), and a three-byte label packed as an integer
     * @return matching label and presence flag
     */
    @JvmStatic fun constellationAtB1875(rightAscension: Double, declination: Double, boundaries: DoubleArray): Constellation = JSky.constellationAtB1875(rightAscension, declination, boundaries)

    /**
     * Call `rm_sky_mean_obliquity_batch` once for the input arrays.
     * @param jdTt input array in scalar units
     * @return all outputs and the first error; empty arrays are accepted
     */
    @JvmStatic fun meanObliquityBatch(jdTt: DoubleArray): BatchResult = JSky.meanObliquityBatch(jdTt)

    /**
     * Call `rm_sky_greenwich_mean_sidereal_time_batch` once for the input arrays.
     * @param jdUt1 input array in scalar units
     * @return all outputs and the first error; empty arrays are accepted
     */
    @JvmStatic fun greenwichMeanSiderealTimeBatch(jdUt1: DoubleArray): BatchResult = JSky.greenwichMeanSiderealTimeBatch(jdUt1)

    /**
     * Call `rm_sky_illuminated_fraction_batch` once for the input arrays.
     * @param phaseAngle input array in scalar units
     * @return all outputs and the first error; empty arrays are accepted
     */
    @JvmStatic fun illuminatedFractionBatch(phaseAngle: DoubleArray): BatchResult = JSky.illuminatedFractionBatch(phaseAngle)

    /**
     * Call `rm_sky_tt_from_ut1_batch` once for the input arrays.
     * @param jdUt1 input array in scalar units
     * @param deltaT input array in scalar units
     * @return all outputs and the first error; empty arrays are accepted
     */
    @JvmStatic fun ttFromUt1Batch(jdUt1: DoubleArray, deltaT: DoubleArray): BatchResult = JSky.ttFromUt1Batch(jdUt1, deltaT)

    /**
     * Call `rm_sky_ut1_from_tt_batch` once for the input arrays.
     * @param jdTt input array in scalar units
     * @param deltaT input array in scalar units
     * @return all outputs and the first error; empty arrays are accepted
     */
    @JvmStatic fun ut1FromTtBatch(jdTt: DoubleArray, deltaT: DoubleArray): BatchResult = JSky.ut1FromTtBatch(jdTt, deltaT)

}
