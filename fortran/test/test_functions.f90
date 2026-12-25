! Tests of constellation_at, constellation_at_b1875 and local_solar_eclipse against the reference
! files of the repository, read in place. RICEMATH_FIXTURES names tests/fixtures (default ../tests/fixtures);
! the local eclipse file is tests/reference/local_solar_eclipse.tsv, next to it.
program test_functions
  use, intrinsic :: iso_c_binding
  use ricemath_sky
  implicit none
  integer :: failures = 0
  character(len=512) :: fixtures

  call get_environment_variable('RICEMATH_FIXTURES', fixtures)
  if (len_trim(fixtures) == 0) fixtures = '../tests/fixtures'
  call test_constellations()
  call test_local_eclipse()
  call test_invalid_inputs()
  if (failures /= 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' check(s)'
    stop 1
  end if
  print '(a)', 'functions: all checks passed'

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'check failed: ', what
    end if
  end subroutine check

  ! Split line at tabs into fields (up to 12).
  subroutine split_tabs(line, fields, n)
    character(len=*), intent(in) :: line
    character(len=1024), intent(out) :: fields(12)
    integer, intent(out) :: n
    integer :: start, i
    n = 0
    start = 1
    fields = ' '
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(min(i, len(line)):min(i, len(line))) == achar(9)) then
        if (n < 12) then
          n = n + 1
          fields(n) = line(start:i - 1)
        end if
        start = i + 1
      end if
    end do
  end subroutine split_tabs

  real(c_double) function number(text)
    character(len=*), intent(in) :: text
    integer :: ios
    read (text, *, iostat=ios) number
    if (ios /= 0) number = 0.0_c_double
  end function number

  ! Rows 'ra_low,ra_high,dec_low,label' joined by ';'; '-' is the empty table.
  subroutine parse_rows(text, rows)
    character(len=*), intent(in) :: text
    type(sky_constellation_boundary), allocatable, intent(out) :: rows(:)
    integer :: count, i, start, p, c1, c2, c3
    character(len=1024) :: item
    if (trim(text) == '-') then
      allocate (rows(0))
      return
    end if
    count = 1
    do i = 1, len_trim(text)
      if (text(i:i) == ';') count = count + 1
    end do
    allocate (rows(count))
    start = 1
    do p = 1, count
      i = index(text(start:), ';')
      if (i == 0) then
        item = text(start:len_trim(text))
      else
        item = text(start:start + i - 2)
        start = start + i
      end if
      c1 = index(item, ',')
      c2 = c1 + index(item(c1 + 1:), ',')
      c3 = c2 + index(item(c2 + 1:), ',')
      rows(p)%ra_low = number(item(1:c1 - 1))
      rows(p)%ra_high = number(item(c1 + 1:c2 - 1))
      rows(p)%dec_low = number(item(c2 + 1:c3 - 1))
      rows(p)%abbreviation = [item(c3 + 1:c3 + 1), item(c3 + 2:c3 + 2), item(c3 + 3:c3 + 3)]
    end do
  end subroutine parse_rows

  ! Scenario: both constellation functions give the match (or the error) of every fixture row.
  subroutine test_constellations()
    character(len=2048) :: line
    character(len=1024) :: f(12)
    character(len=3) :: want
    type(sky_constellation_boundary), allocatable :: rows(:)
    type(sky_constellation) :: out
    type(sky_error) :: err
    integer :: u, ios, n, replayed, errors
    open (newunit=u, file=trim(fixtures) // '/constellations.tsv', status='old', action='read', iostat=ios)
    call check(ios == 0, 'open constellations.tsv')
    if (ios /= 0) return
    replayed = 0
    errors = 0
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split_tabs(line, f, n)
      if (n < 8) cycle
      if (f(6)(1:5) == 'NULL:') cycle   ! a null pointer exists only at the C boundary
      call parse_rows(trim(f(6)), rows)
      if (trim(f(1)) == 'constellation_at') then
        call sky_constellation_at(number(f(3)), number(f(4)), number(f(5)), rows, out, err)
      else
        call sky_constellation_at_b1875(number(f(3)), number(f(4)), rows, out, err)
      end if
      if (f(7)(1:13) == 'InvalidInput:') then
        call check(err%kind == SKY_INVALID_INPUT .and. trim(err%field) == trim(f(7)(14:)), &
          'error of ' // trim(f(1)) // ' ' // trim(f(2)))
        errors = errors + 1
      else
        want = ' '
        if (trim(f(8)) /= '-') want = trim(f(8))
        call check(err%code == 0, 'no error of ' // trim(f(1)) // ' ' // trim(f(2)))
        call check(sky_constellation_label(out) == want, 'match of ' // trim(f(1)) // ' ' // trim(f(2)))
      end if
      replayed = replayed + 1
    end do
    close (u)
    call check(replayed >= 60, 'constellation rows replayed')
    call check(errors >= 5, 'constellation error rows replayed')
  end subroutine test_constellations

  ! Scenario: local_solar_eclipse is within the tolerance of the O and X routes of each row.
  subroutine test_local_eclipse()
    character(len=2048) :: line
    character(len=1024) :: f(12)
    type(sky_local_eclipse) :: out
    type(sky_error) :: err
    integer :: u, ios, n, rows
    real(c_double) :: y, o, tol, x
    logical :: known
    open (newunit=u, file=trim(fixtures) // '/../reference/local_solar_eclipse.tsv', status='old', &
      action='read', iostat=ios)
    call check(ios == 0, 'open local_solar_eclipse.tsv')
    if (ios /= 0) return
    rows = 0
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split_tabs(line, f, n)
      if (n < 11) cycle
      call sky_local_solar_eclipse(number(f(3)), number(f(4)), number(f(5)), number(f(6)), number(f(7)), out, err)
      call check(err%code == 0, 'no error of local_solar_eclipse ' // trim(f(2)))
      call pick(out, trim(f(2)), y, known)
      call check(known, 'field ' // trim(f(2)))
      o = number(f(8))
      tol = number(f(10))
      x = number(f(11))
      call check(abs(y - o) <= tol, 'route O of ' // trim(f(2)))
      call check(abs(y - x) <= tol + abs(x - o), 'route X of ' // trim(f(2)))
      rows = rows + 1
    end do
    close (u)
    call check(rows > 50, 'local eclipse rows replayed')
  end subroutine test_local_eclipse

  subroutine pick(e, name, y, known)
    type(sky_local_eclipse), intent(in) :: e
    character(len=*), intent(in) :: name
    real(c_double), intent(out) :: y
    logical, intent(out) :: known
    known = .true.
    y = 0.0_c_double
    select case (name)
    case ('kind'); y = 0.0_c_double; if (e%has_eclipse /= 0) y = real(e%kind + 1, c_double)
    case ('max'); y = e%maximum_jd_tt
    case ('max_alt'); y = e%maximum_sun_altitude
    case ('c1'); y = e%first_contact_jd_tt
    case ('c1_alt'); y = e%first_contact_sun_altitude
    case ('c2'); y = e%second_contact_jd_tt
    case ('c2_alt'); y = e%second_contact_sun_altitude
    case ('c3'); y = e%third_contact_jd_tt
    case ('c3_alt'); y = e%third_contact_sun_altitude
    case ('c4'); y = e%fourth_contact_jd_tt
    case ('c4_alt'); y = e%fourth_contact_sun_altitude
    case ('magnitude'); y = e%magnitude
    case ('ratio'); y = e%moon_sun_ratio
    case default; known = .false.
    end select
  end subroutine pick

  ! Scenario: one invalid input gives an error that names it; no value crosses the call.
  subroutine test_invalid_inputs()
    type(sky_local_eclipse) :: out
    type(sky_constellation) :: c
    type(sky_error) :: err
    type(sky_constellation_boundary) :: rows(1)
    rows(1) = sky_constellation_boundary(0.0_c_double, 6.0_c_double, -1.5_c_double, ['N', 'e', 'a'])
    call sky_local_solar_eclipse(2460409.26_c_double, 69.0_c_double, 1.6_c_double, -1.7_c_double, &
      100.0_c_double, out, err)
    call check(err%kind == SKY_INVALID_INPUT .and. trim(err%field) == 'latitude', 'latitude out of range')
    call sky_local_solar_eclipse(2460409.26_c_double, 69.0_c_double, 0.5_c_double, -1.7_c_double, &
      2.0e5_c_double, out, err)
    call check(err%kind == SKY_INVALID_INPUT .and. trim(err%field) == 'height_m', 'height out of range')
    call sky_constellation_at_b1875(1.0_c_double, 2.0_c_double, rows, c, err)
    call check(err%kind == SKY_INVALID_INPUT .and. trim(err%field) == 'declination', 'declination out of range')
    call sky_constellation_at_b1875(1.0_c_double, 0.5_c_double, rows, c, err)
    call check(err%code == 0 .and. sky_constellation_label(c) == 'Nea', 'good call after bad call')
  end subroutine test_invalid_inputs
end program test_functions
