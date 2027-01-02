      *> Test of the five batch calls: the bits of each result equal the scalar call for lengths
      *> 0, 1, 64 and 65, and one invalid element is NaN with its index in the error record.
identification division.
program-id. batch-test.
data division.
working-storage section.
copy "rmsky-constants.cpy".
copy "rmsky-types.cpy".
01 call-kind usage binary-long.
01 len-pos usage binary-long.
01 count-c usage binary-double unsigned.
01 count-ok usage binary-double unsigned.
01 first-table.
   05 first-item usage comp-2 occurs 65.
01 first-bytes redefines first-table.
   05 first-raw pic x(8) occurs 65.
01 second-table.
   05 second-item usage comp-2 occurs 65.
01 out-table.
   05 out-item usage comp-2 occurs 65.
01 out-bytes redefines out-table.
   05 out-raw pic x(8) occurs 65.
01 one-value.
   05 one-item usage comp-2.
01 one-bytes redefines one-value pic x(8).
01 one-first usage comp-2.
01 one-second usage comp-2.
01 nan-value.
   05 nan-item usage comp-2.
01 nan-bytes redefines nan-value pic x(8).
01 st usage binary-long.
01 i usage binary-long.
01 failures usage binary-long value 0.
01 start-first usage comp-2.
01 delta usage comp-2 value 0.001.
01 step-first usage comp-2 value 0.01.
01 offset usage comp-2.
01 n usage binary-long.

procedure division.
main-para.
    perform varying call-kind from 1 by 1 until call-kind > 5
        perform varying len-pos from 1 by 1 until len-pos > 4
            evaluate len-pos
            when 1 move 0 to n
            when 2 move 1 to n
            when 3 move 64 to n
            when other move 65 to n
            end-evaluate
            perform check-length
        end-perform
        perform check-invalid
    end-perform
    if failures not = 0
        display "FAILED: " failures " check(s)"
        stop run returning 1
    end-if
    display "batch: all checks passed"
    stop run.

*> Fill both input tables for n elements.
fill-inputs.
    move 2451545 to start-first
    if call-kind = 3
        move 0.5 to start-first
    end-if
    perform varying i from 1 by 1 until i > 65
        move i to offset
        multiply step-first by offset giving offset
        add start-first to offset giving first-item(i)
        move i to offset
        multiply delta by offset giving offset
        add 69 to offset giving second-item(i)
    end-perform.

*> Call the batch function once for n elements (n in count-c).
run-batch.
    move n to count-c
    move zero to error-detail-code error-detail-set
    evaluate call-kind
    when 1
        call "rm_sky_mean_obliquity_batch" using by reference first-table
            by value count-c by reference out-table by value count-c
            by reference rm-sky-error-detail returning st
    when 2
        call "rm_sky_greenwich_mean_sidereal_time_batch" using by reference first-table
            by value count-c by reference out-table by value count-c
            by reference rm-sky-error-detail returning st
    when 3
        call "rm_sky_illuminated_fraction_batch" using by reference first-table
            by value count-c by reference out-table by value count-c
            by reference rm-sky-error-detail returning st
    when 4
        call "rm_sky_tt_from_ut1_batch" using by reference first-table
            by value count-c by reference second-table by value count-c
            by reference out-table by value count-c
            by reference rm-sky-error-detail returning st
    when other
        call "rm_sky_ut1_from_tt_batch" using by reference first-table
            by value count-c by reference second-table by value count-c
            by reference out-table by value count-c
            by reference rm-sky-error-detail returning st
    end-evaluate.

*> Scalar call for element i into one-value.
run-scalar.
    move first-item(i) to one-first
    move second-item(i) to one-second
    evaluate call-kind
    when 1
        call "rm_sky_mean_obliquity" using by value one-first
            by reference one-item rm-sky-error-detail returning st
    when 2
        call "rm_sky_greenwich_mean_sidereal_time" using by value one-first
            by reference one-item rm-sky-error-detail returning st
    when 3
        call "rm_sky_illuminated_fraction" using by value one-first
            by reference one-item rm-sky-error-detail returning st
    when 4
        call "rm_sky_tt_from_ut1" using by value one-first by value one-second
            by reference one-item rm-sky-error-detail returning st
    when other
        call "rm_sky_ut1_from_tt" using by value one-first by value one-second
            by reference one-item rm-sky-error-detail returning st
    end-evaluate.

check-length.
    perform fill-inputs
    perform run-batch
    if st not = RM-SKY-OK
        add 1 to failures
        display "FAIL: batch status for length " n
    end-if
    perform varying i from 1 by 1 until i > n
        perform run-scalar
        if one-bytes not = out-raw(i)
            add 1 to failures
            display "FAIL: bits differ, call " call-kind " element " i
        end-if
    end-perform.

check-invalid.
    perform fill-inputs
    move x"000000000000F07F" to nan-bytes
    move nan-item to first-item(4)
    move 5 to n
    perform run-batch
    if st = RM-SKY-OK
        add 1 to failures
        display "FAIL: no error for an invalid element, call " call-kind
    end-if
    if error-detail-index not = 3
        add 1 to failures
        display "FAIL: index of the invalid element, call " call-kind
    end-if
    if out-raw(4) not = x"000000000000F87F"
        add 1 to failures
        display "FAIL: invalid element is not NaN, call " call-kind
    end-if
    perform varying i from 1 by 1 until i > 5
        if i not = 4
            perform run-scalar
            if one-bytes not = out-raw(i)
                add 1 to failures
                display "FAIL: valid element bits, call " call-kind " element " i
            end-if
        end-if
    end-perform.
end program batch-test.
