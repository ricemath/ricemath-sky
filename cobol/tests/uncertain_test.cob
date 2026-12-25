      *> Tests of the -U programs: the reference table, the plain bits, the note, errors, a jump.
      *> The table path is the first argument of the program (default: tests/data/uncertain_reference.tsv).
identification division.
program-id. uncertain-test.
environment division.
input-output section.
file-control.
    select ref-file assign to ref-path organization is line sequential file status is ref-st.
data division.
file section.
fd ref-file.
01 ref-line pic x(600).
working-storage section.
copy "rmsky-types.cpy".
copy "rmsky-uncertain.cpy".
01 ref-path pic x(200) value "tests/data/uncertain_reference.tsv".
01 ref-st pic xx.
01 fname pic x(40).
01 f-out pic x(8).
01 f-fields.
   05 f-field pic x(40) occurs 10.
01 num-text pic x(64).
01 x-in usage comp-2 occurs 4.
01 g-ref usage comp-2 occurs 4.
01 want usage comp-2.
01 got usage comp-2.
01 tol usage comp-2.
01 plain usage comp-2.
01 kk usage binary-long.
01 ii usage binary-long.
01 n-fn usage binary-long.
01 st usage binary-long.
01 ok-flag usage binary-long.
01 rows-run pic 9(4) value 0.
01 failures pic 9(4) value 0.
01 seen-functions pic x(200) value spaces.
01 tab-char pic x value x"09".
01 iyear usage binary-long signed value 2026.
01 imonth usage binary-long signed value 12.
01 cmd-arg pic x(200).
procedure division.
main-line.
    accept cmd-arg from command-line
    if cmd-arg not = spaces
        move cmd-arg to ref-path
    end-if
    perform reference-table
    perform plain-bits
    perform near-limit-note
    perform bad-std-dev
    perform jump-note
    display "rows run " rows-run
    if rows-run = 0
        add 1 to failures
    end-if
    if failures = 0
        display "uncertain COBOL: all checks passed"
        stop run
    end-if
    display "FAILED: " failures " check(s)"
    move 1 to return-code
    stop run.

check-close.
    compute tol = 0.000000001 * function abs(want) + 0.000000000001
    if function abs(got - want) > tol
        add 1 to failures
        display "mismatch " function trim(fname) " got " got " want " want
    end-if.

reference-table.
    open input ref-file
    if ref-st not = "00"
        display "cannot open " function trim(ref-path)
        add 1 to failures
        exit paragraph
    end-if
    perform until 1 = 0
        read ref-file at end exit perform end-read
        if ref-line(1:1) = "#" or ref-line(1:8) = "function"
            exit perform cycle
        end-if
        move spaces to fname f-out
        move spaces to f-fields
        unstring ref-line delimited by tab-char into fname f-out f-field(1) f-field(2) f-field(3)
            f-field(4) f-field(5) f-field(6) f-field(7) f-field(8)
        end-unstring
        perform table-row
    end-perform
    close ref-file.

table-row.
    move 0 to n-fn
    evaluate function trim(fname)
        when "ecliptic_to_equatorial" move 3 to n-fn
        when "equatorial_to_horizontal" move 3 to n-fn
        when "angular_separation" move 4 to n-fn
        when "phase_angle" move 3 to n-fn
        when "illuminated_fraction" move 1 to n-fn
        when other exit paragraph
    end-evaluate
    perform varying ii from 1 by 1 until ii > n-fn
        move function concatenate(function trim(f-field(ii)), x"00") to num-text
        call "rmt_num" using num-text x-in(ii)
        move x-in(ii) to rmsky-u-value(ii)
        move 0.000001 to rmsky-u-std(ii)
        move function concatenate(function trim(f-field(ii + 4)), x"00") to num-text
        call "rmt_num" using num-text g-ref(ii)
    end-perform
    evaluate function trim(fname)
        when "ecliptic_to_equatorial"
            call "sky-ecliptic-to-equatorial-u" using rmsky-u-values rmsky-u-stds
                rmsky-u-out-values rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes
                rmsky-u-status rmsky-u-error
        when "equatorial_to_horizontal"
            call "sky-equatorial-to-horizontal-u" using rmsky-u-values rmsky-u-stds
                rmsky-u-out-values rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes
                rmsky-u-status rmsky-u-error
        when "angular_separation"
            call "sky-angular-separation-u" using rmsky-u-values rmsky-u-stds
                rmsky-u-out-values rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes
                rmsky-u-status rmsky-u-error
        when "phase_angle"
            call "sky-phase-angle-u" using rmsky-u-values rmsky-u-stds
                rmsky-u-out-values rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes
                rmsky-u-status rmsky-u-error
        when "illuminated_fraction"
            call "sky-illuminated-fraction-u" using rmsky-u-values rmsky-u-stds
                rmsky-u-out-values rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes
                rmsky-u-status rmsky-u-error
    end-evaluate
    if rmsky-u-status not = 0
        add 1 to failures
        display "status " rmsky-u-status " " function trim(rmsky-u-error)
        exit paragraph
    end-if
    add 1 to rows-run
    move function numval(f-out) to kk
    perform varying ii from 1 by 1 until ii > n-fn
        move g-ref(ii) to want
        move rmsky-u-grad(kk * n-fn + ii) to got
        perform check-close
    end-perform.

plain-bits.
    move 2026.9 to plain
    call "rm_sky_delta_t" using by value plain by reference got rm-sky-error-detail
        returning st
    move 2026.9 to rmsky-u-value(1)
    move 0.1 to rmsky-u-std(1)
    call "sky-delta-t-u" using rmsky-u-values rmsky-u-stds rmsky-u-out-values
        rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes rmsky-u-status rmsky-u-error
    move rmsky-u-out-value(1) to want
    move "delta_t bits" to fname
    call "rmt_same" using got want returning ok-flag
    if ok-flag = 0 or rmsky-u-status not = 0 or rmsky-u-note(1) not = spaces
        add 1 to failures
        display "plain and uncertain value differ"
    end-if.

near-limit-note.
    move 1.5707 to rmsky-u-value(1)
    move 0.001 to rmsky-u-std(1)
    move 1600 to rmsky-u-value(2)
    move 0 to rmsky-u-std(2)
    call "sky-geocentric-observer-u" using rmsky-u-values rmsky-u-stds
        rmsky-u-out-values rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes
        rmsky-u-status rmsky-u-error
    if rmsky-u-status not = 0 or rmsky-u-note(1) not = "near_limit: latitude"
        add 1 to failures
        display "near_limit note: " rmsky-u-status " [" function trim(rmsky-u-note(1)) "]"
    end-if
    if rmsky-u-out-value(1) = 0
        add 1 to failures
        display "near_limit gives no full result"
    end-if.

bad-std-dev.
    move -1 to rmsky-u-std(1)
    call "sky-geocentric-observer-u" using rmsky-u-values rmsky-u-stds
        rmsky-u-out-values rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes
        rmsky-u-status rmsky-u-error
    if rmsky-u-status = 0 or rmsky-u-error(1:16) not = "error: std_dev: "
        add 1 to failures
        display "bad std_dev: " rmsky-u-status " [" function trim(rmsky-u-error) "]"
    end-if
    move 1.9 to rmsky-u-value(1)
    move 0 to rmsky-u-std(1)
    call "sky-geocentric-observer-u" using rmsky-u-values rmsky-u-stds
        rmsky-u-out-values rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes
        rmsky-u-status rmsky-u-error
    if rmsky-u-status = 0 or rmsky-u-error(1:7) not = "error: "
        add 1 to failures
        display "core error: " rmsky-u-status " [" function trim(rmsky-u-error) "]"
    end-if.

jump-note.
    move 1920 to rmsky-u-value(1)
    move 0.5 to rmsky-u-std(1)
    call "sky-delta-t-u" using rmsky-u-values rmsky-u-stds rmsky-u-out-values
        rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes rmsky-u-status rmsky-u-error
    if rmsky-u-status not = 8 or rmsky-u-error(1:7) not = "error: "
        add 1 to failures
        display "jump, no output left: " rmsky-u-status " " function trim(rmsky-u-error)
    end-if
    move 0 to rmsky-u-value(1)
    move 0.5 to rmsky-u-value(2)
    move 0.5 to rmsky-u-value(3)
    move 0 to rmsky-u-std(1) rmsky-u-std(2)
    move 0.001 to rmsky-u-std(3)
    call "sky-equatorial-to-horizontal-u" using rmsky-u-values rmsky-u-stds
        rmsky-u-out-values rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes
        rmsky-u-status rmsky-u-error
    if rmsky-u-status not = 0 or rmsky-u-note(2)(1:12) not = "unavailable:"
        add 1 to failures
        display "jump, output unavailable: " rmsky-u-status " [" function trim(rmsky-u-note(2)) "]"
    end-if.
