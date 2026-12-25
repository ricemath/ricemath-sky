      *> Shared by the -U programs: turns the C notes and the error detail into text.
identification division.
program-id. rmsky-u-finish.
data division.
working-storage section.
01 k usage binary-long.
01 kind usage binary-long.
01 pos usage binary-long.
01 reason pic x(128).
01 field-name pic x(32).
linkage section.
01 status-in usage binary-long signed.
01 det.
   05 det-code usage binary-long signed.
   05 det-set usage binary-long unsigned.
   05 filler pic x(40).
   05 det-field pic x(32).
   05 det-reason pic x(128).
01 raw-notes.
   05 raw-note usage binary-long occurs 8.
01 in-names.
   05 in-name pic x(32) occurs 8.
01 n-in usage binary-long.
01 m-out usage binary-long.
01 texts.
   05 text-line pic x(80) occurs 7.
01 err-text pic x(180).
procedure division using status-in det raw-notes in-names n-in m-out texts err-text.
main-line.
    move spaces to texts
    move spaces to err-text
    if status-in not = 0
        move det-field to field-name
        move det-reason to reason
        inspect field-name replacing all low-value by space
        inspect reason replacing all low-value by space
        string "error: " delimited by size
               function trim(field-name) delimited by size
               ": " delimited by size
               function trim(reason) delimited by size
               into err-text
        end-string
        goback
    end-if
    perform varying k from 1 by 1 until k > m-out
        move function mod(raw-note(k), 256) to kind
        compute pos = raw-note(k) / 256
        evaluate kind
            when 1
                if pos >= 1 and pos <= n-in
                    string "near_limit: " delimited by size
                           function trim(in-name(pos)) delimited by size
                           into text-line(k)
                    end-string
                else
                    move "near_limit: a seam is near" to text-line(k)
                end-if
            when 2
                move "unavailable: no single slope, value and std_dev are NaN" to text-line(k)
            when other
                continue
        end-evaluate
    end-perform
    goback.
end program rmsky-u-finish.
