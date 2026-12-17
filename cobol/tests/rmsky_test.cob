      *> Test of the COBOL binding. It replays the fixtures of the
      *> repository, then compares the other functions with direct C calls.
identification division.
program-id. rmsky-test.
environment division.
input-output section.
file-control.
    select fx assign to "tests/fixtures/values.tsv"
        organization line sequential file status fx-status.
data division.
file section.
fd fx.
01 line-in pic x(600).
working-storage section.
copy "rmsky-constants.cpy".
copy "rmsky-types.cpy".
01 fx-status pic xx.
01 eof-flag pic x value "n".
01 fn pic x(40).
01 vtag pic x(40).
01 arg-texts.
   05 atxt pic x(40) occurs 7.
01 want pic x(40).
01 o-text pic x(40).
01 odec-text pic x(60).
01 tol-text pic x(40).
01 period-text pic x(8).
01 x-text pic x(40).
01 num-text pic x(64).
01 a usage comp-2 occurs 7.
01 g usage comp-2 occurs 8.
01 r usage comp-2 occurs 8.
01 y usage comp-2.
01 y2 usage comp-2.
01 o-val usage comp-2.
01 x-val usage comp-2.
01 tol-val usage comp-2.
01 gap usage comp-2.
01 n usage binary-long.
01 ng usage binary-long.
01 case-id usage binary-long.
01 st usage binary-long.
01 rc usage binary-long.
01 ok usage binary-long.
01 tau usage binary-long.
01 has usage binary-long.
01 kind usage binary-long.
01 zero-i usage binary-long value 0.
01 i-year usage binary-long signed.
01 i-month usage binary-long unsigned.
01 i-day usage binary-long unsigned.
01 u1 usage binary-long unsigned.
01 u2 usage binary-long unsigned.
01 body-ctx.
   05 body-values usage comp-2 occurs 3.
01 body-ptr usage pointer.
01 nil usage pointer value null.
01 pp usage procedure-pointer.
01 pp2 usage procedure-pointer.
01 name-ptr usage pointer.
01 rows-run pic 9(6) value 0.
01 checks pic 9(6) value 0.
01 failures pic 9(6) value 0.
01 jdx usage comp-2.
01 k-epoch usage comp-2.
01 k-ma usage comp-2.
01 k-mm usage comp-2.
01 k-one usage comp-2.
01 k-ecc usage comp-2.
01 k-start usage comp-2.
01 k-end usage comp-2.
01 k-sunr usage comp-2.
01 k-plr usage comp-2.
01 k-unix usage comp-2.
01 k-dt usage comp-2.
01 k-lat usage comp-2.
01 k-lon usage comp-2.
01 k-h usage comp-2.
01 k-slon usage comp-2.
01 k-half usage comp-2.
01 k-dec usage comp-2.
01 k-obl usage comp-2.
linkage section.
01 c-string pic x(32).
procedure division.
main-line.
    move z"2461000.5" to num-text
    call "rmt_num" using num-text jdx
    move z"2451545" to num-text
    call "rmt_num" using num-text k-epoch
    move z"0.1" to num-text
    call "rmt_num" using num-text k-ma
    move z"0.0172" to num-text
    call "rmt_num" using num-text k-mm
    move z"1" to num-text
    call "rmt_num" using num-text k-one
    move z"0.0167" to num-text
    call "rmt_num" using num-text k-ecc
    move z"2451544" to num-text
    call "rmt_num" using num-text k-start
    move z"2451546" to num-text
    call "rmt_num" using num-text k-end
    move z"696000" to num-text
    call "rmt_num" using num-text k-sunr
    move z"6051" to num-text
    call "rmt_num" using num-text k-plr
    move z"1800000000" to num-text
    call "rmt_num" using num-text k-unix
    move z"69" to num-text
    call "rmt_num" using num-text k-dt
    move z"0.7" to num-text
    call "rmt_num" using num-text k-lat
    move z"-1.8" to num-text
    call "rmt_num" using num-text k-lon
    move z"1600" to num-text
    call "rmt_num" using num-text k-h
    move z"1.5" to num-text
    call "rmt_num" using num-text k-slon
    move z"0.5" to num-text
    call "rmt_num" using num-text k-half
    move z"0.3" to num-text
    call "rmt_num" using num-text k-dec
    move z"0.409" to num-text
    call "rmt_num" using num-text k-obl
    perform replay-fixtures
    perform compare-with-c
    perform error-helpers
    display "cobol: " rows-run " fixture rows, " checks
        " other checks, " failures " failures"
    if failures > 0 or rows-run < 3000
        move 1 to return-code
    else
        move 0 to return-code
    end-if
    stop run.

replay-fixtures.
    open input fx
    if fx-status not = "00"
        display "cannot open the fixtures"
        move 1 to return-code
        stop run
    end-if
    perform until eof-flag = "y"
        read fx
            at end move "y" to eof-flag
            not at end
                if line-in(1:1) not = "#" and line-in(1:9) not = "function" & x"09"
                    perform one-row
                end-if
        end-read
    end-perform
    close fx.

one-row.
    move spaces to fn vtag arg-texts want o-text odec-text tol-text
        period-text x-text
    unstring line-in delimited by x"09" into fn vtag atxt(1) atxt(2)
        atxt(3) atxt(4) atxt(5) atxt(6) atxt(7) want o-text odec-text
        tol-text period-text x-text
    end-unstring
    perform varying n from 1 by 1 until n > 7
        move 0 to a(n)
        if atxt(n) not = "-"
            move spaces to num-text
            string atxt(n) delimited by space x"00" into num-text
            call "rmt_num" using num-text a(n)
        end-if
    end-perform
    move all x"00" to rm-sky-error-detail
    move 1 to has
    move -1 to st
    add 1 to rows-run
    evaluate fn
    when "julian_day"
        move a(1) to i-year
        move a(2) to i-month
        call "rm_sky_julian_day" using by value i-year i-month by value a(3)
            by reference y rm-sky-error-detail returning st
    when "calendar_date"
        call "rm_sky_calendar_date" using by value a(1)
            by reference rm-sky-calendar-date-values rm-sky-error-detail returning st
        evaluate vtag
            when "year" move calendar-date-year to y
            when "month" move calendar-date-month to y
            when "day" move calendar-date-day to y
        end-evaluate
    when "delta_t"
        call "rm_sky_delta_t" using by value a(1)
            by reference y rm-sky-error-detail returning st
    when "tt_from_ut1"
        call "rm_sky_tt_from_ut1" using by value a(1) by value a(2)
            by reference y rm-sky-error-detail returning st
    when "ut1_from_tt"
        call "rm_sky_ut1_from_tt" using by value a(1) by value a(2)
            by reference y rm-sky-error-detail returning st
    when "mean_obliquity"
        call "rm_sky_mean_obliquity" using by value a(1)
            by reference y rm-sky-error-detail returning st
    when "greenwich_mean_sidereal_time"
        call "rm_sky_greenwich_mean_sidereal_time" using by value a(1)
            by reference y rm-sky-error-detail returning st
    when "greenwich_apparent_sidereal_time"
        call "rm_sky_greenwich_apparent_sidereal_time" using by value a(1) by value a(2)
            by reference y rm-sky-error-detail returning st
    when "angular_separation"
        call "rm_sky_angular_separation" using by value a(1) by value a(2) by value a(3) by value a(4)
            by reference y rm-sky-error-detail returning st
    when "refraction_from_apparent"
        call "rm_sky_refraction_from_apparent" using by value a(1) by value a(2) by value a(3)
            by reference y rm-sky-error-detail returning st
    when "refraction_from_true"
        call "rm_sky_refraction_from_true" using by value a(1) by value a(2) by value a(3)
            by reference y rm-sky-error-detail returning st
    when "phase_angle"
        call "rm_sky_phase_angle" using by value a(1) by value a(2) by value a(3)
            by reference y rm-sky-error-detail returning st
    when "illuminated_fraction"
        call "rm_sky_illuminated_fraction" using by value a(1)
            by reference y rm-sky-error-detail returning st
    when "bright_limb_angle"
        call "rm_sky_bright_limb_angle" using by value a(1) by value a(2) by value a(3) by value a(4)
            by reference y rm-sky-error-detail returning st
    when "nutation"
        call "rm_sky_nutation" using by value a(1)
            by reference rm-sky-nutation-values rm-sky-error-detail returning st
        evaluate vtag
            when "longitude" move nutation-longitude to y
            when "obliquity" move nutation-obliquity to y
        end-evaluate
    when "ecliptic_to_equatorial"
        call "rm_sky_ecliptic_to_equatorial" using by value a(1) by value a(2) by value a(3)
            by reference rm-sky-equatorial rm-sky-error-detail returning st
        evaluate vtag
            when "right_ascension" move equatorial-right-ascension to y
            when "declination" move equatorial-declination to y
        end-evaluate
    when "equatorial_to_horizontal"
        call "rm_sky_equatorial_to_horizontal" using by value a(1) by value a(2) by value a(3)
            by reference rm-sky-horizontal rm-sky-error-detail returning st
        evaluate vtag
            when "azimuth" move horizontal-azimuth to y
            when "altitude" move horizontal-altitude to y
        end-evaluate
    when "sun_position"
        call "rm_sky_sun_position" using by value a(1)
            by reference rm-sky-sun-position-values rm-sky-error-detail returning st
        evaluate vtag
            when "true_longitude" move sun-position-true-longitude to y
            when "apparent_longitude" move sun-position-apparent-longitude to y
            when "distance" move sun-position-distance to y
            when "right_ascension" move sun-position-right-ascension to y
            when "declination" move sun-position-declination to y
        end-evaluate
    when "moon_position"
        call "rm_sky_moon_position" using by value a(1)
            by reference rm-sky-moon-position-values rm-sky-error-detail returning st
        evaluate vtag
            when "longitude" move moon-position-longitude to y
            when "latitude" move moon-position-latitude to y
            when "distance" move moon-position-distance to y
            when "parallax" move moon-position-parallax to y
            when "apparent_longitude" move moon-position-apparent-longitude to y
            when "right_ascension" move moon-position-right-ascension to y
            when "declination" move moon-position-declination to y
        end-evaluate
    when "geocentric_observer"
        call "rm_sky_geocentric_observer" using by value a(1) by value a(2)
            by reference rm-sky-observer-position rm-sky-error-detail returning st
        evaluate vtag
            when "rho_sin" move observer-position-rho-sin to y
            when "rho_cos" move observer-position-rho-cos to y
        end-evaluate
    when "topocentric_equatorial"
        call "rm_sky_topocentric_equatorial" using by value a(1) by value a(2) by value a(3) by value a(4) by value a(5) by value a(6)
            by reference rm-sky-equatorial rm-sky-error-detail returning st
        evaluate vtag
            when "right_ascension" move equatorial-right-ascension to y
            when "declination" move equatorial-declination to y
        end-evaluate
    when "moon_illumination"
        call "rm_sky_moon_illumination" using by value a(1)
            by reference rm-sky-moon-illumination-values rm-sky-error-detail returning st
        evaluate vtag
            when "elongation" move moon-illumination-elongation to y
            when "phase_angle" move moon-illumination-phase-angle to y
            when "illuminated_fraction" move moon-illumination-illuminated-fraction to y
        end-evaluate
    when "next_moon_quarter"
        call "rm_sky_next_moon_quarter" using by value a(1)
            by reference rm-sky-moon-quarter rm-sky-error-detail returning st
        evaluate vtag
            when "quarter" move moon-quarter-quarter to y
            when "jd_tt" move moon-quarter-jd-tt to y
        end-evaluate
    when "sun_rise_set"
        call "rm_sky_sun_rise_set" using by value a(1) by value a(2) by value a(3) by value a(4)
            by reference rm-sky-day-events rm-sky-error-detail returning st
        evaluate vtag
            when "rise"
            when "civil/rise"
            when "nautical/rise"
            when "astronomical/rise"
                move day-events-rise to y
                move day-events-has-rise to has
            when "transit"
            when "civil/transit"
            when "nautical/transit"
            when "astronomical/transit"
                move day-events-transit to y
                move day-events-has-transit to has
            when "set"
            when "civil/set"
            when "nautical/set"
            when "astronomical/set"
                move day-events-set to y
                move day-events-has-set to has
        end-evaluate
    when "moon_rise_set"
        call "rm_sky_moon_rise_set" using by value a(1) by value a(2) by value a(3) by value a(4)
            by reference rm-sky-day-events rm-sky-error-detail returning st
        evaluate vtag
            when "rise"
            when "civil/rise"
            when "nautical/rise"
            when "astronomical/rise"
                move day-events-rise to y
                move day-events-has-rise to has
            when "transit"
            when "civil/transit"
            when "nautical/transit"
            when "astronomical/transit"
                move day-events-transit to y
                move day-events-has-transit to has
            when "set"
            when "civil/set"
            when "nautical/set"
            when "astronomical/set"
                move day-events-set to y
                move day-events-has-set to has
        end-evaluate
    when "twilight"
        evaluate vtag(1:1)
            when "c" move RM-SKY-TWILIGHT-CIVIL to kind
            when "n" move RM-SKY-TWILIGHT-NAUTICAL to kind
            when other move RM-SKY-TWILIGHT-ASTRONOMICAL to kind
        end-evaluate
        call "rm_sky_twilight" using by value a(1) by value a(2) by value a(3) by value a(4) by value kind
            by reference rm-sky-day-events rm-sky-error-detail returning st
        evaluate vtag
            when "rise"
            when "civil/rise"
            when "nautical/rise"
            when "astronomical/rise"
                move day-events-rise to y
                move day-events-has-rise to has
            when "transit"
            when "civil/transit"
            when "nautical/transit"
            when "astronomical/transit"
                move day-events-transit to y
                move day-events-has-transit to has
            when "set"
            when "civil/set"
            when "nautical/set"
            when "astronomical/set"
                move day-events-set to y
                move day-events-has-set to has
        end-evaluate
    when "rise_transit_set"
        move a(5) to body-values(1)
        move a(6) to body-values(2)
        move a(7) to body-values(3)
        set body-ptr to address of body-ctx
        set pp to entry "cbbody"
        call "rm_sky_rise_transit_set" using by value a(1) by value a(2) by value a(3) by value a(4) by value pp body-ptr
            by reference rm-sky-day-events rm-sky-error-detail returning st
        evaluate vtag
            when "rise"
            when "civil/rise"
            when "nautical/rise"
            when "astronomical/rise"
                move day-events-rise to y
                move day-events-has-rise to has
            when "transit"
            when "civil/transit"
            when "nautical/transit"
            when "astronomical/transit"
                move day-events-transit to y
                move day-events-has-transit to has
            when "set"
            when "civil/set"
            when "nautical/set"
            when "astronomical/set"
                move day-events-set to y
                move day-events-has-set to has
        end-evaluate
    end-evaluate
    perform judge-row.

judge-row.
    move 1 to ok
    evaluate true
    when want = "Absent"
        if st not = 0 or has not = 0
            move 0 to ok
        end-if
    when want = "NoValue"
        if function mod(st, 256) not = RM-SKY-NO-VALUE
            move 0 to ok
        end-if
    when want(1:13) = "InvalidInput:"
        move spaces to num-text
        unstring error-detail-field delimited by x"00" into num-text
        if function mod(st, 256) not = RM-SKY-INVALID-INPUT
            or num-text not = want(14:)
            move 0 to ok
        end-if
    when other
        if st not = 0 or has = 0
            move 0 to ok
        else
            perform judge-value
        end-if
    end-evaluate
    if ok = 0
        add 1 to failures
        if failures < 20
            display "FAIL " function trim(fn) " " function trim(vtag)
                " status " st " row " rows-run
        end-if
    end-if.

judge-value.
    move 0 to tau
    if period-text = "tau"
        move 1 to tau
    end-if
    move spaces to num-text
    string o-text delimited by space x"00" into num-text
    call "rmt_num" using num-text o-val
    move spaces to num-text
    string tol-text delimited by space x"00" into num-text
    call "rmt_num" using num-text tol-val
    call "rmt_close" using y o-val tol-val by value tau returning ok
    if ok = 1 and x-text not = "-"
    move spaces to num-text
    string x-text delimited by space x"00" into num-text
    call "rmt_num" using num-text x-val
        compute gap = function abs(x-val - o-val)
        if tau = 1 and gap > 3.2
            compute gap = 6.283185307179586 - gap
        end-if
        add gap to tol-val
        call "rmt_close" using y x-val tol-val by value tau returning ok
    end-if.

compare-with-c.
    call "rm_sky_next_apsis_kepler" using by value jdx by value zero-i by value k-epoch by value k-ma by value k-mm by value k-one by value k-ecc
        by reference rm-sky-apsis-event rm-sky-error-detail returning st
    move apsis-event-jd-tt to g(1)
    move apsis-event-distance to g(2)
    move 1 to case-id
    move 2 to ng
    perform check-ref
    set pp to entry "cbdist"
    call "rm_sky_next_apsis_search" using by value k-epoch by value zero-i by value k-one by value pp by value nil
        by reference rm-sky-apsis-event rm-sky-error-detail returning st
    move apsis-event-jd-tt to g(1)
    move apsis-event-distance to g(2)
    move 2 to case-id
    move 2 to ng
    perform check-ref
    set pp to entry "cbsun"
    set pp2 to entry "cbplanet"
    call "rm_sky_planet_transit_search" using by value k-start by value k-end by value k-sunr by value k-plr by value pp by value pp2 by value nil
        by reference rm-sky-transit rm-sky-error-detail returning st
    move transit-has-transit to g(1)
    move transit-has-interior to g(2)
    move transit-exterior-ingress to g(3)
    move transit-interior-ingress to g(4)
    move transit-greatest to g(5)
    move transit-interior-egress to g(6)
    move transit-exterior-egress to g(7)
    move transit-min-separation to g(8)
    move 3 to case-id
    move 8 to ng
    perform check-ref
    move 2024 to i-year
    move 12 to i-month
    move 31 to i-day
    call "rm_sky_day_of_year" using by value i-year by value i-month by value i-day
        by reference u1 rm-sky-error-detail returning st
    move u1 to g(1)
    move 4 to case-id
    move 1 to ng
    perform check-ref
    move 2027 to i-year
    call "rm_sky_gregorian_easter" using by value i-year
        by reference u1 u2 rm-sky-error-detail returning st
    move u1 to g(1)
    move u2 to g(2)
    move 5 to case-id
    move 2 to ng
    perform check-ref
    call "rm_sky_day_of_week" using by value jdx
        by reference u1 rm-sky-error-detail returning st
    move u1 to g(1)
    move 6 to case-id
    move 1 to ng
    perform check-ref
    call "rm_sky_jd_from_unix" using by value k-unix
        by reference y rm-sky-error-detail returning st
    move y to g(1)
    move 7 to case-id
    move 1 to ng
    perform check-ref
    call "rm_sky_moon_topocentric" using by value jdx by value k-dt by value k-lat by value k-lon by value k-h
        by reference rm-sky-equatorial rm-sky-error-detail returning st
    move equatorial-right-ascension to g(1)
    move equatorial-declination to g(2)
    move 8 to case-id
    move 2 to ng
    perform check-ref
    call "rm_sky_equation_of_time" using by value jdx
        by reference y rm-sky-error-detail returning st
    move y to g(1)
    move 9 to case-id
    move 1 to ng
    perform check-ref
    call "rm_sky_sun_hour_angle" using by value jdx by value k-dt by value k-lon
        by reference y rm-sky-error-detail returning st
    move y to g(1)
    move 10 to case-id
    move 1 to ng
    perform check-ref
    call "rm_sky_sun_horizontal" using by value jdx by value k-dt by value k-lat by value k-lon
        by reference rm-sky-horizontal rm-sky-error-detail returning st
    move horizontal-azimuth to g(1)
    move horizontal-altitude to g(2)
    move 11 to case-id
    move 2 to ng
    perform check-ref
    call "rm_sky_next_moon_apsis" using by value jdx
        by reference rm-sky-moon-apsis rm-sky-error-detail returning st
    move moon-apsis-perigee to g(1)
    move moon-apsis-jd-tt to g(2)
    move moon-apsis-distance to g(3)
    move 12 to case-id
    move 3 to ng
    perform check-ref
    call "rm_sky_next_moon_node" using by value jdx
        by reference rm-sky-moon-node rm-sky-error-detail returning st
    move moon-node-ascending to g(1)
    move moon-node-jd-tt to g(2)
    move 13 to case-id
    move 2 to ng
    perform check-ref
    call "rm_sky_next_lunar_eclipse" using by value jdx
        by reference rm-sky-lunar-eclipse rm-sky-error-detail returning st
    move lunar-eclipse-kind to g(1)
    move lunar-eclipse-jd-tt to g(2)
    move lunar-eclipse-separation to g(3)
    move lunar-eclipse-umbral-magnitude to g(4)
    move lunar-eclipse-penumbral-magnitude to g(5)
    move 14 to case-id
    move 5 to ng
    perform check-ref
    call "rm_sky_next_solar_eclipse" using by value jdx
        by reference rm-sky-solar-eclipse rm-sky-error-detail returning st
    move solar-eclipse-kind to g(1)
    move solar-eclipse-jd-tt to g(2)
    move solar-eclipse-axis-distance to g(3)
    move 15 to case-id
    move 3 to ng
    perform check-ref
    call "rm_sky_next_solar_longitude" using by value jdx by value k-slon
        by reference y rm-sky-error-detail returning st
    move y to g(1)
    move 16 to case-id
    move 1 to ng
    perform check-ref
    move 2027 to i-year
    move 1 to i-month
    call "rm_sky_equinox_solstice" using by value i-year by value i-month
        by reference y rm-sky-error-detail returning st
    move y to g(1)
    move 17 to case-id
    move 1 to ng
    perform check-ref
    call "rm_sky_lunar_shadow_radii" using by value jdx
        by reference y y2 rm-sky-error-detail returning st
    move y to g(1)
    move y2 to g(2)
    move 18 to case-id
    move 2 to ng
    perform check-ref
    call "rm_sky_parallactic_angle" using by value k-half by value k-dec by value k-lat
        by reference y rm-sky-error-detail returning st
    move y to g(1)
    move 19 to case-id
    move 1 to ng
    perform check-ref
    call "rm_sky_unix_from_jd" using by value jdx
        by reference y rm-sky-error-detail returning st
    move y to g(1)
    move 20 to case-id
    move 1 to ng
    perform check-ref
    call "rm_sky_moon_horizontal" using by value jdx by value k-dt by value k-lat by value k-lon by value k-h
        by reference rm-sky-horizontal rm-sky-error-detail returning st
    move horizontal-azimuth to g(1)
    move horizontal-altitude to g(2)
    move 21 to case-id
    move 2 to ng
    perform check-ref
    call "rm_sky_equatorial_to_ecliptic" using by value k-one by value k-dec by value k-obl
        by reference rm-sky-ecliptic rm-sky-error-detail returning st
    move ecliptic-longitude to g(1)
    move ecliptic-latitude to g(2)
    move 22 to case-id
    move 2 to ng
    perform check-ref
    call "rm_sky_horizontal_to_equatorial" using by value k-one by value k-dec by value k-lat
        by reference rm-sky-hour-angle-declination rm-sky-error-detail returning st
    move hour-angle-declination-hour-angle to g(1)
    move hour-angle-declination-declination to g(2)
    move 23 to case-id
    move 2 to ng
    perform check-ref
    call "rm_sky_precess_equatorial" using by value k-one by value k-dec by value k-epoch by value jdx
        by reference rm-sky-equatorial rm-sky-error-detail returning st
    move equatorial-right-ascension to g(1)
    move equatorial-declination to g(2)
    move 24 to case-id
    move 2 to ng
    perform check-ref
    call "rm_sky_equatorial_to_galactic" using by value k-one by value k-dec
        by reference rm-sky-galactic rm-sky-error-detail returning st
    move galactic-longitude to g(1)
    move galactic-latitude to g(2)
    move 25 to case-id
    move 2 to ng
    perform check-ref
    call "rm_sky_galactic_to_equatorial" using by value k-one by value k-dec
        by reference rm-sky-equatorial rm-sky-error-detail returning st
    move equatorial-right-ascension to g(1)
    move equatorial-declination to g(2)
    move 26 to case-id
    move 2 to ng
    perform check-ref
    continue.

check-ref.
    add 1 to checks
    call "rmt_ref" using by value case-id by reference r(1) returning rc
    move 1 to ok
    if st not = 0 or rc not = 0
        move 0 to ok
    end-if
    perform varying n from 1 by 1 until n > ng or ok = 0
        call "rmt_same" using g(n) r(n) returning ok
    end-perform
    if ok = 0
        add 1 to failures
        display "FAIL C case " case-id " status " st
    end-if.

error-helpers.
    add 1 to checks
    call "rm_sky_error_kind" using by value 513 returning st
    if st not = RM-SKY-INVALID-INPUT
        add 1 to failures
        display "FAIL error_kind"
    end-if
    add 1 to checks
    call "rm_sky_error_kind_name" using by value 513 returning name-ptr
    set address of c-string to name-ptr
    if c-string(1:13) not = "invalid_input"
        add 1 to failures
        display "FAIL error_kind_name"
    end-if
    add 1 to checks
    call "rm_sky_version" returning name-ptr
    set address of c-string to name-ptr
    if c-string(1:2) not = "0."
        add 1 to failures
        display "FAIL version"
    end-if.
end program rmsky-test.
