      *> Callbacks. A CALL inside a callback must pass three items or more:
      *> GnuCOBOL 3 keeps the item count of the last CALL, and a smaller count
      *> sets the later parameters of the next callback to NULL.
identification division.
program-id. cbbody.
data division.
linkage section.
copy "rmsky-types.cpy".
01 ctx.
   05 ctx-values usage comp-2 occurs 3.
01 jd usage comp-2.
procedure division using ctx by value jd by reference rm-sky-body-state
.
    move ctx-values(1) to body-state-right-ascension
    move ctx-values(2) to body-state-declination
    move ctx-values(3) to body-state-standard-altitude
    move 0 to return-code
    goback.
end program cbbody.

identification division.
program-id. cbdist.
data division.
linkage section.
01 ctx usage pointer.
01 jd usage comp-2.
01 dist usage comp-2.
procedure division using by value ctx by value jd by reference dist
.
    call "rmt_dist" using by value jd by reference dist dist
    goback.
end program cbdist.

identification division.
program-id. cbsun.
data division.
linkage section.
copy "rmsky-types.cpy".
01 ctx usage pointer.
01 jd usage comp-2.
procedure division using by value ctx by value jd
    by reference rm-sky-sky-position.
    call "rmt_sun" using by value jd by reference rm-sky-sky-position rm-sky-sky-position
    goback.
end program cbsun.

identification division.
program-id. cbplanet.
data division.
linkage section.
copy "rmsky-types.cpy".
01 ctx usage pointer.
01 jd usage comp-2.
procedure division using by value ctx by value jd
    by reference rm-sky-sky-position.
    call "rmt_planet" using by value jd by reference rm-sky-sky-position rm-sky-sky-position
    goback.
end program cbplanet.
