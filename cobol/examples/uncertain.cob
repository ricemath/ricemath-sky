      *> A plain call and a -U call, and how to read the note field.
identification division.
program-id. uncertain-example.
data division.
working-storage section.
copy "rmsky-uncertain.cpy".
copy "rmsky-types.cpy".
01 plain-year usage comp-2 value 2026.9.
01 plain-delta-t usage comp-2.
01 st usage binary-long.
01 shown pic -9.9999999999.
procedure division.
main-line.
    display "Plain call"
    call "rm_sky_delta_t" using by value plain-year by reference plain-delta-t
        rm-sky-error-detail returning st
    move plain-delta-t to shown
    display "status " st " delta_t " shown
    display "Uncertain call"
    move 2026.9 to rmsky-u-value(1)
    move 0.1 to rmsky-u-std(1)
    call "sky-delta-t-u" using rmsky-u-values rmsky-u-stds rmsky-u-out-values
        rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes rmsky-u-status rmsky-u-error
    move rmsky-u-out-value(1) to shown
    display "status " rmsky-u-status " value " shown
    move rmsky-u-out-std(1) to shown
    display "std_dev " shown
    display "note [" function trim(rmsky-u-note(1)) "]"

    display "Near the pole"
    move 1.5707 to rmsky-u-value(1)
    move 0.001 to rmsky-u-std(1)
    move 1600 to rmsky-u-value(2)
    move 0 to rmsky-u-std(2)
    call "sky-geocentric-observer-u" using rmsky-u-values rmsky-u-stds rmsky-u-out-values
        rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes rmsky-u-status rmsky-u-error
    display "status " rmsky-u-status
    display "note [" function trim(rmsky-u-note(1)) "]"

    display "A bad standard deviation"
    move -1 to rmsky-u-std(1)
    call "sky-geocentric-observer-u" using rmsky-u-values rmsky-u-stds rmsky-u-out-values
        rmsky-u-out-stds rmsky-u-out-grad rmsky-u-notes rmsky-u-status rmsky-u-error
    display "status " rmsky-u-status
    display function trim(rmsky-u-error)
    stop run.
