      *> Sunrise and sunset in Denver, and how to read an error.
identification division.
program-id. example.
data division.
working-storage section.
copy "rmsky-constants.cpy".
copy "rmsky-types.cpy".
01 st usage binary-long.
01 i-year usage binary-long signed value 2026.
01 i-month usage binary-long unsigned value 12.
01 day-of-month usage comp-2 value 17.
01 jd usage comp-2.
01 delta-t usage comp-2.
01 mid-year usage comp-2 value 2026.96.
*> Radians in one degree.
01 one-degree usage comp-2 value 0.0174532925199433.
01 latitude usage comp-2.
01 longitude usage comp-2.
01 event-jd usage comp-2.
01 minutes-of-day pic 9(5).
01 hh pic 99.
01 mm pic 99.
01 label-text pic x(8).
01 field-name pic x(32).
01 code-out pic 9(5).
procedure division.
main-line.
    call "rm_sky_julian_day" using by value i-year i-month day-of-month
        by reference jd rm-sky-error-detail returning st
    perform stop-on-error
    call "rm_sky_delta_t" using by value mid-year
        by reference delta-t rm-sky-error-detail returning st
    perform stop-on-error
    move 39.7392 to latitude
    multiply one-degree by latitude
    move -104.9903 to longitude
    multiply one-degree by longitude
    call "rm_sky_sun_rise_set" using by value jd by value delta-t
        by value latitude by value longitude
        by reference rm-sky-day-events rm-sky-error-detail returning st
    perform stop-on-error
    display "Denver, 2026-12-17, times in UT"
    if day-events-has-rise = 1
        move "Sunrise" to label-text
        move day-events-rise to event-jd
        perform show-time
    end-if
    if day-events-has-set = 1
        move "Sunset" to label-text
        move day-events-set to event-jd
        perform show-time
    end-if

    move 2 to latitude
    call "rm_sky_sun_rise_set" using by value jd by value delta-t
        by value latitude by value longitude
        by reference rm-sky-day-events rm-sky-error-detail returning st
    if st not = RM-SKY-OK
        move spaces to field-name
        unstring error-detail-field delimited by x"00" into field-name
        compute code-out = function mod(st, 256)
        display "Error kind " code-out ", input " function trim(field-name)
    end-if
    move 0 to return-code
    stop run.

show-time.
    compute minutes-of-day rounded = (event-jd - jd) * 1440
    divide minutes-of-day by 60 giving hh remainder mm
    display function trim(label-text) " " hh ":" mm.

stop-on-error.
    if st not = RM-SKY-OK
        display "error " st
        move 1 to return-code
        stop run
    end-if.
end program example.
