      *> Test of constellation_at, constellation_at_b1875 and local_solar_eclipse against the
      *> reference files of the repository, read in place, and of one invalid input each.
identification division.
program-id. functions-test.
data division.
working-storage section.
copy "rmsky-constants.cpy".
copy "rmsky-types.cpy".
01 sun-year usage binary-long signed.
01 sun-month usage binary-long signed.
01 sun-day usage binary-long signed.
01 sun-offset usage comp-2.
01 sun-lat usage comp-2.
01 sun-lon usage comp-2.
01 sun-count usage binary-long value 0.
01 sun-view based.
   05 clock-hour usage comp-2 occurs 9.
   05 clock-present usage binary-long signed occurs 9.
01 sun-slot usage binary-long.
01 line-in pic x(2100).
01 line-z pic x(2101).
01 fld pic x(1100) occurs 12.
01 path-z pic x(80).
01 num-text pic x(64).
01 st usage binary-long.
01 got usage binary-long.
01 kind-of-st usage binary-long.
01 n-rows usage binary-long.
01 rows-ptr usage pointer.
01 nil usage pointer value null.
01 count-c usage binary-double unsigned.
01 ra usage comp-2.
01 dec usage comp-2.
01 jd usage comp-2.
01 dt usage comp-2.
01 lat usage comp-2.
01 lon usage comp-2.
01 hgt usage comp-2.
01 y usage comp-2.
01 o-val usage comp-2.
01 x-val usage comp-2.
01 tol usage comp-2.
01 want-label pic x(3).
01 got-label pic x(3).
01 field-name pic x(32).
01 replayed pic 9(6) value 0.
01 errors pic 9(6) value 0.
01 eclipse-rows pic 9(6) value 0.
01 failures pic 9(6) value 0.
01 ok-a usage binary-long.
01 ok-b usage binary-long.
01 big-lat usage comp-2 value 1.6.
01 big-height usage comp-2 value 200000.0.
01 jd-eclipse usage comp-2 value 2460409.26.
01 dt-eclipse usage comp-2 value 69.0.
01 lat-ok usage comp-2 value 0.5.
01 lon-ok usage comp-2 value -1.7.
01 h100 usage comp-2 value 100.0.
01 one usage comp-2 value 1.0.
01 half usage comp-2 value 0.5.
procedure division.
main-line.
    perform sun-times
    perform constellations
    perform local-eclipses
    perform invalid-inputs
    display "cobol functions: " replayed " constellation rows, " errors " error rows, "
        eclipse-rows " eclipse rows, " failures " failures"
    if failures > 0 or replayed < 60 or errors < 5 or eclipse-rows < 50
        move 1 to return-code
    else
        display "functions: all checks passed"
        move 0 to return-code
    end-if
    stop run.

split-line.
    move low-values to line-z
    move line-in to line-z
    perform varying got from 1 by 1 until got > 12
        move spaces to fld(got)
    end-perform
    unstring line-in delimited by x"09" into fld(1) fld(2) fld(3) fld(4) fld(5)
        fld(6) fld(7) fld(8) fld(9) fld(10) fld(11) fld(12)
    end-unstring.

number-of.
    *> Convert num-text (zero ended) to y.
    call "rmt_num" using num-text y.

open-file.
    call "rmt_open" using path-z returning got
    if got = 0
        display "cannot open " path-z
        add 1 to failures
    end-if.

constellations.
    move z"tests/fixtures/constellations.tsv" to path-z
    perform open-file
    perform until 1 = 0
        move low-values to line-in
        call "rmt_line" using line-in by value 2100 returning got
        if got = 0
            exit perform
        end-if
        inspect line-in replacing all x"00" by space
        if line-in(1:1) = "#" or line-in(1:8) = "function"
            continue
        else
            perform constellation-row
        end-if
    end-perform.

constellation-row.
    perform split-line
    move low-values to num-text
    string function trim(fld(3)) x"00" delimited by size into num-text
    perform number-of
    move y to ra
    move low-values to num-text
    string function trim(fld(4)) x"00" delimited by size into num-text
    perform number-of
    move y to dec
    move low-values to num-text
    string function trim(fld(5)) x"00" delimited by size into num-text
    if fld(5)(1:1) = "-"
        move 0 to jd
    else
        perform number-of
        move y to jd
    end-if
    move spaces to line-z
    string function trim(fld(6)) x"00" delimited by size into line-z
    move 0 to count-c
    if fld(6)(1:5) = "NULL:"
        set rows-ptr to null
        move function numval(fld(6)(6:)) to count-c
    else
        call "rmt_parse" using line-z by reference rows-ptr returning n-rows
        move n-rows to count-c
    end-if
    move low-values to rm-sky-constellation
    if function trim(fld(1)) = "constellation_at"
        call "rm_sky_constellation_at" using by value ra by value dec by value jd
            by value rows-ptr by value count-c
            by reference rm-sky-constellation rm-sky-error-detail returning st
    else
        call "rm_sky_constellation_at_b1875" using by value ra by value dec
            by value rows-ptr by value count-c
            by reference rm-sky-constellation rm-sky-error-detail returning st
    end-if
    if fld(7)(1:13) = "InvalidInput:"
        move fld(7)(14:) to field-name
        call "rm_sky_error_kind" using by value st returning kind-of-st
        if kind-of-st not = RM-SKY-INVALID-INPUT
           or error-detail-field(1:function length(function trim(field-name)))
              not = function trim(field-name)
            add 1 to failures
            display "FAIL error of " function trim(fld(1)) " " function trim(fld(2))
        end-if
        add 1 to errors
    else
        move spaces to want-label
        if fld(8)(1:1) not = "-"
            move fld(8)(1:3) to want-label
        end-if
        move spaces to got-label
        if constellation-has-match not = 0
            move constellation-abbreviation to got-label
        end-if
        if st not = 0 or got-label not = want-label
            add 1 to failures
            display "FAIL match of " function trim(fld(1)) " " function trim(fld(2))
        end-if
    end-if
    add 1 to replayed.

local-eclipses.
    move z"tests/reference/local_solar_eclipse.tsv" to path-z
    perform open-file
    perform until 1 = 0
        move low-values to line-in
        call "rmt_line" using line-in by value 2100 returning got
        if got = 0
            exit perform
        end-if
        inspect line-in replacing all x"00" by space
        if line-in(1:1) = "#" or line-in(1:8) = "function"
            continue
        else
            perform eclipse-row
        end-if
    end-perform.

get-field.
    *> y = the number in fld(n-rows).
    move low-values to num-text
    string function trim(fld(n-rows)) x"00" delimited by size into num-text
    perform number-of.

eclipse-row.
    perform split-line
    move 3 to n-rows
    perform get-field
    move y to jd
    move 4 to n-rows
    perform get-field
    move y to dt
    move 5 to n-rows
    perform get-field
    move y to lat
    move 6 to n-rows
    perform get-field
    move y to lon
    move 7 to n-rows
    perform get-field
    move y to hgt
    move 8 to n-rows
    perform get-field
    move y to o-val
    move 10 to n-rows
    perform get-field
    move y to tol
    move 11 to n-rows
    perform get-field
    move y to x-val
    move low-values to rm-sky-local-eclipse
    call "rm_sky_local_solar_eclipse" using by value jd by value dt by value lat
        by value lon by value hgt by reference rm-sky-local-eclipse
        rm-sky-error-detail returning st
    if st not = 0
        add 1 to failures
        display "FAIL status of " function trim(fld(2))
    end-if
    perform pick-field
    call "rmt_close" using y o-val tol by value 0 returning ok-a
    call "rmt_close_x" using y o-val x-val tol by value 0 returning ok-b
    if ok-a = 0 or ok-b = 0
        add 1 to failures
        display "FAIL value of " function trim(fld(2)) " " y
    end-if
    add 1 to eclipse-rows.

pick-field.
    move 0 to y
    evaluate function trim(fld(2))
    when "kind"
        if local-eclipse-has-eclipse not = 0
            compute y = local-eclipse-kind + 1
        end-if
    when "max" move local-eclipse-maximum-jd-tt to y
    when "max_alt" move local-eclipse-maximum-altitude to y
    when "c1" move local-eclipse-first-jd-tt to y
    when "c1_alt" move local-eclipse-first-altitude to y
    when "c2" move local-eclipse-second-jd-tt to y
    when "c2_alt" move local-eclipse-second-altitude to y
    when "c3" move local-eclipse-third-jd-tt to y
    when "c3_alt" move local-eclipse-third-altitude to y
    when "c4" move local-eclipse-fourth-jd-tt to y
    when "c4_alt" move local-eclipse-fourth-altitude to y
    when "magnitude" move local-eclipse-magnitude to y
    when "ratio" move local-eclipse-moon-sun-ratio to y
    when other
        add 1 to failures
        display "FAIL unknown field " function trim(fld(2))
    end-evaluate.

invalid-inputs.
    call "rm_sky_local_solar_eclipse" using by value jd-eclipse by value dt-eclipse
        by value big-lat by value lon-ok by value h100
        by reference rm-sky-local-eclipse rm-sky-error-detail returning st
    call "rm_sky_error_kind" using by value st returning kind-of-st
    if kind-of-st not = RM-SKY-INVALID-INPUT or error-detail-field(1:8) not = "latitude"
        add 1 to failures
        display "FAIL latitude out of range"
    end-if
    call "rm_sky_local_solar_eclipse" using by value jd-eclipse by value dt-eclipse
        by value lat-ok by value lon-ok by value big-height
        by reference rm-sky-local-eclipse rm-sky-error-detail returning st
    call "rm_sky_error_kind" using by value st returning kind-of-st
    if kind-of-st not = RM-SKY-INVALID-INPUT or error-detail-field(1:8) not = "height_m"
        add 1 to failures
        display "FAIL height out of range"
    end-if
    move z"0.0,6.0,-1.5,Nea" to line-z
    call "rmt_parse" using line-z by reference rows-ptr returning n-rows
    move n-rows to count-c
    move 2.0 to dec
    call "rm_sky_constellation_at_b1875" using by value one by value dec
        by value rows-ptr by value count-c
        by reference rm-sky-constellation rm-sky-error-detail returning st
    call "rm_sky_error_kind" using by value st returning kind-of-st
    if kind-of-st not = RM-SKY-INVALID-INPUT or error-detail-field(1:11) not = "declination"
        add 1 to failures
        display "FAIL declination out of range"
    end-if
    call "rm_sky_constellation_at_b1875" using by value one by value half
        by value rows-ptr by value count-c
        by reference rm-sky-constellation rm-sky-error-detail returning st
    if st not = 0 or constellation-abbreviation not = "Nea"
        add 1 to failures
        display "FAIL good call after bad call"
    end-if.

sun-times.
    set address of sun-view to address of rm-sky-sun-times-values
    move z"tests/data/whole_task.tsv" to path-z
    perform open-file
    perform until 1 = 0
        move low-values to line-in
        call "rmt_line" using line-in by value 2100 returning got
        if got = 0 exit perform end-if
        inspect line-in replacing all x"00" by space
        perform split-line
        if fld(1) = "sun_times"
            compute sun-year = function numval(fld(3))
            compute sun-month = function numval(fld(4))
            compute sun-day = function numval(fld(5))
            move low-values to num-text
            move function trim(fld(6)) to num-text
            perform number-of
            move y to sun-offset
            move low-values to num-text
            move function trim(fld(7)) to num-text
            perform number-of
            move y to sun-lat
            move low-values to num-text
            move function trim(fld(8)) to num-text
            perform number-of
            move y to sun-lon
            call "rm_sky_sun_times" using by value sun-year sun-month sun-day
                sun-offset sun-lat sun-lon
                by reference rm-sky-sun-times-values rm-sky-error-detail returning st
            evaluate function trim(fld(2))
              when "sunrise" move 1 to sun-slot
              when "noon" move 2 to sun-slot
              when "sunset" move 3 to sun-slot
              when "civil_dawn" move 4 to sun-slot
              when "civil_dusk" move 5 to sun-slot
              when "nautical_dawn" move 6 to sun-slot
              when "nautical_dusk" move 7 to sun-slot
              when "astronomical_dawn" move 8 to sun-slot
              when "astronomical_dusk" move 9 to sun-slot
              when other move 0 to sun-slot
            end-evaluate
            if st not = 0 or sun-slot = 0
                add 1 to failures
            else
                if fld(9) = "-"
                    if clock-present(sun-slot) not = 0 add 1 to failures end-if
                else
                    move low-values to num-text
                    move function trim(fld(9)) to num-text
                    perform number-of
                    move y to o-val
                    move low-values to num-text
                    move function trim(fld(10)) to num-text
                    perform number-of
                    move y to tol
                    if clock-present(sun-slot) not = 1 or
                        function abs(clock-hour(sun-slot) - o-val) > tol
                        add 1 to failures
                    end-if
                end-if
            end-if
            add 1 to sun-count
        end-if
    end-perform
    if sun-count not = 45 add 1 to failures end-if
    display "sun times replay: " sun-count " rows".

end program functions-test.
