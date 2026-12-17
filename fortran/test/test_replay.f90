! Replays the cases of the repository fixtures through the Fortran binding.
! The input is the native results file (RICEMATH_SKY_RESULTS): one R line per fixture row
! with the argument bits, the status code, the result bits and the name of the field in error.
! Results must equal the bits of the native result; a NaN equals any NaN.
! Callback of the replay test: a body whose state is constant.
module replay_callbacks
  use, intrinsic :: iso_c_binding
  use ricemath_sky
  implicit none
contains

  function body_callback(ctx, jd_tt, out) bind(C) result(code)
    type(c_ptr), value :: ctx
    real(c_double), value :: jd_tt
    type(sky_body_state), intent(out) :: out
    integer(c_int32_t) :: code
    type(sky_body_state), pointer :: state
    call c_f_pointer(ctx, state)
    out = state
    code = 0
    if (jd_tt /= jd_tt) code = 1
  end function body_callback
end module replay_callbacks

program test_replay
  use replay_callbacks, only: body_callback
  use, intrinsic :: iso_c_binding
  use, intrinsic :: iso_fortran_env, only: int64, real64
  use ricemath_sky
  implicit none

  integer, parameter :: max_values = 16
  integer, parameter :: function_count = 27
  character(len=32) :: seen_names(function_count)
  integer :: seen = 0
  integer :: rows = 0, failures = 0, end_count = -1
  character(len=:), allocatable :: path
  character(len=4096) :: line
  character(len=64) :: fields(7)
  integer :: unit, status, length

  call get_environment_variable('RICEMATH_SKY_RESULTS', length=length)
  if (length == 0) then
    write (*, '(a)') 'RICEMATH_SKY_RESULTS must name the native fixture results file'
    error stop 2
  end if
  allocate (character(len=length) :: path)
  call get_environment_variable('RICEMATH_SKY_RESULTS', value=path)
  open (newunit=unit, file=path, status='old', action='read', iostat=status)
  if (status /= 0) then
    write (*, '(2a)') 'cannot open ', path
    error stop 2
  end if
  do
    read (unit, '(a)', iostat=status) line
    if (status /= 0) exit
    if (line(1:4) == 'END ') then
      read (line(5:), *) end_count
      cycle
    end if
    call replay_line(line)
  end do
  close (unit)

  if (end_count /= rows) then
    write (*, '(a,i0,a,i0)') 'R lines ', rows, ' /= END ', end_count
    failures = failures + 1
  end if
  if (seen /= function_count) then
    write (*, '(a,i0,a,i0)') 'functions replayed ', seen, ' /= ', function_count
    failures = failures + 1
  end if
  if (failures > 0) then
    write (*, '(i0,a)') failures, ' replay failures'
    error stop 1
  end if
  write (*, '(a,i0,a)') 'replay ok: ', rows, ' rows'

contains

  subroutine replay_line(text)
    character(len=*), intent(in) :: text
    character(len=1024) :: arg_text, res_text
    real(real64) :: args(max_values), want(max_values), got(max_values)
    integer :: n_args, n_want, n_got, code, k, pos, start, count
    logical :: known

    ! Split the line at tabs into seven fields.
    count = 0
    start = 1
    fields = ' '
    do pos = 1, len_trim(text) + 1
      if (pos > len_trim(text) .or. text(min(pos, len(text)):min(pos, len(text))) == char(9)) then
        count = count + 1
        if (count <= 7 .and. pos > start) fields(count) = text(start:pos - 1)
        start = pos + 1
      end if
    end do
    if (count /= 7 .or. trim(fields(1)) /= 'R') then
      write (*, '(2a)') 'invalid native fixture line: ', trim(text(1:min(60, len(text))))
      failures = failures + 1
      return
    end if
    rows = rows + 1
    call remember(trim(fields(2)))
    ! The argument and result fields may be longer than the 64 characters of a field.
    call field_text(text, 4, arg_text)
    call field_text(text, 6, res_text)
    call decode(arg_text, args, n_args)
    call decode(res_text, want, n_want)
    read (fields(5), *) code
    call dispatch(trim(fields(2)), args, got, n_got, k, known, trim(fields(7)))
    if (.not. known) then
      write (*, '(2a)') 'unknown function ', trim(fields(2))
      failures = failures + 1
      return
    end if
    if (code /= 0 .or. k /= 0) then
      if (k /= code) then
        write (*, '(4a,2(a,i0))') trim(fields(2)), ' ', trim(fields(3)), ': code ', k, ' /= ', code
        failures = failures + 1
      end if
      return
    end if
    if (n_got /= n_want) then
      write (*, '(4a,2(a,i0))') trim(fields(2)), ' ', trim(fields(3)), ': length ', n_got, ' /= ', n_want
      failures = failures + 1
      return
    end if
    do pos = 1, n_got
      if (same_bits(got(pos), want(pos))) cycle
      write (*, '(4a,i0)') trim(fields(2)), ' ', trim(fields(3)), ': bits differ at ', pos
      failures = failures + 1
      exit
    end do
  end subroutine replay_line

  subroutine remember(name)
    character(len=*), intent(in) :: name
    integer :: j
    do j = 1, seen
      if (seen_names(j) == name) return
    end do
    if (seen < function_count) then
      seen = seen + 1
      seen_names(seen) = name
    end if
  end subroutine remember

  ! Copy tab-separated field number index (1-based) of text into out.
  subroutine field_text(text, index, out)
    character(len=*), intent(in) :: text
    integer, intent(in) :: index
    character(len=*), intent(out) :: out
    integer :: pos, start, count
    out = ' '
    count = 1
    start = 1
    do pos = 1, len_trim(text) + 1
      if (pos > len_trim(text)) then
        if (count == index) out = text(start:len_trim(text))
        exit
      end if
      if (text(pos:pos) == char(9)) then
        if (count == index) then
          if (pos > start) out = text(start:pos - 1)
          exit
        end if
        count = count + 1
        start = pos + 1
      end if
    end do
  end subroutine field_text

  ! Decode comma-separated hexadecimal words of IEEE doubles ('-' or empty: none).
  subroutine decode(text, values, count)
    character(len=*), intent(in) :: text
    real(real64), intent(out) :: values(:)
    integer, intent(out) :: count
    integer :: pos, start, last
    integer(int64) :: bits
    count = 0
    last = len_trim(text)
    if (last == 0) return
    if (text(1:last) == '-') return
    start = 1
    do pos = 1, last + 1
      if (pos > last .or. text(min(pos, last):min(pos, last)) == ',') then
        read (text(start:pos - 1), '(Z16)') bits
        count = count + 1
        values(count) = transfer(bits, 1.0_real64)
        start = pos + 1
      end if
    end do
  end subroutine decode

  logical function same_bits(x, y)
    real(real64), intent(in) :: x, y
    same_bits = (x /= x .and. y /= y) .or. transfer(x, 1_int64) == transfer(y, 1_int64)
  end function same_bits

  subroutine events(e, got, n)
    type(sky_day_events), intent(in) :: e
    real(real64), intent(inout) :: got(:)
    integer, intent(out) :: n
    got(1:6) = [e%rise, e%transit, e%set, real(e%has_rise, real64), real(e%has_transit, real64), &
                real(e%has_set, real64)]
    n = 6
  end subroutine events

  ! Call one public function with the decoded arguments; k is the status code.
  subroutine dispatch(name, a, got, n, k, known, field)
    character(len=*), intent(in) :: name, field
    real(real64), intent(in) :: a(:)
    real(real64), intent(out) :: got(:)
    integer, intent(out) :: n, k
    logical, intent(out) :: known
    type(sky_error) :: err
    real(real64) :: x
    type(sky_calendar_date_values) :: cd
    type(sky_nutation_values) :: nu
    type(sky_equatorial) :: eq
    type(sky_horizontal) :: hz
    type(sky_sun_position_values) :: sp
    type(sky_moon_position_values) :: mp
    type(sky_observer_position) :: ob
    type(sky_moon_illumination_values) :: mi
    type(sky_moon_quarter) :: mq
    type(sky_day_events) :: de
    type(sky_body_state), target :: state

    known = .true.
    n = 0
    got = 0
    select case (name)
    case ('julian_day')
      call sky_julian_day(int(a(1), c_int32_t), int(a(2), c_int32_t), a(3), x, err)
      got(1) = x; n = 1
    case ('calendar_date')
      call sky_calendar_date(a(1), cd, err)
      got(1:3) = [real(cd%year, real64), real(cd%month, real64), cd%day]; n = 3
    case ('delta_t')
      call sky_delta_t(a(1), x, err); got(1) = x; n = 1
    case ('tt_from_ut1')
      call sky_tt_from_ut1(a(1), a(2), x, err); got(1) = x; n = 1
    case ('ut1_from_tt')
      call sky_ut1_from_tt(a(1), a(2), x, err); got(1) = x; n = 1
    case ('mean_obliquity')
      call sky_mean_obliquity(a(1), x, err); got(1) = x; n = 1
    case ('nutation')
      call sky_nutation(a(1), nu, err); got(1:2) = [nu%longitude, nu%obliquity]; n = 2
    case ('ecliptic_to_equatorial')
      call sky_ecliptic_to_equatorial(a(1), a(2), a(3), eq, err)
      got(1:2) = [eq%right_ascension, eq%declination]; n = 2
    case ('equatorial_to_horizontal')
      call sky_equatorial_to_horizontal(a(1), a(2), a(3), hz, err)
      got(1:2) = [hz%azimuth, hz%altitude]; n = 2
    case ('greenwich_mean_sidereal_time')
      call sky_greenwich_mean_sidereal_time(a(1), x, err); got(1) = x; n = 1
    case ('greenwich_apparent_sidereal_time')
      call sky_greenwich_apparent_sidereal_time(a(1), a(2), x, err); got(1) = x; n = 1
    case ('angular_separation')
      call sky_angular_separation(a(1), a(2), a(3), a(4), x, err); got(1) = x; n = 1
    case ('sun_position')
      call sky_sun_position(a(1), sp, err)
      got(1:5) = [sp%true_longitude, sp%apparent_longitude, sp%distance, sp%right_ascension, &
                  sp%declination]; n = 5
    case ('moon_position')
      call sky_moon_position(a(1), mp, err)
      got(1:7) = [mp%longitude, mp%latitude, mp%distance, mp%parallax, mp%apparent_longitude, &
                  mp%right_ascension, mp%declination]; n = 7
    case ('geocentric_observer')
      call sky_geocentric_observer(a(1), a(2), ob, err)
      got(1:2) = [ob%rho_sin, ob%rho_cos]; n = 2
    case ('topocentric_equatorial')
      call sky_topocentric_equatorial(a(1), a(2), a(3), a(4), a(5), a(6), eq, err)
      got(1:2) = [eq%right_ascension, eq%declination]; n = 2
    case ('refraction_from_apparent')
      call sky_refraction_from_apparent(a(1), a(2), a(3), x, err); got(1) = x; n = 1
    case ('refraction_from_true')
      call sky_refraction_from_true(a(1), a(2), a(3), x, err); got(1) = x; n = 1
    case ('phase_angle')
      call sky_phase_angle(a(1), a(2), a(3), x, err); got(1) = x; n = 1
    case ('illuminated_fraction')
      call sky_illuminated_fraction(a(1), x, err); got(1) = x; n = 1
    case ('bright_limb_angle')
      call sky_bright_limb_angle(a(1), a(2), a(3), a(4), x, err); got(1) = x; n = 1
    case ('moon_illumination')
      call sky_moon_illumination(a(1), mi, err)
      got(1:3) = [mi%elongation, mi%phase_angle, mi%illuminated_fraction]; n = 3
    case ('next_moon_quarter')
      call sky_next_moon_quarter(a(1), mq, err)
      got(1:2) = [real(mq%quarter, real64), mq%jd_tt]; n = 2
    case ('sun_rise_set')
      call sky_sun_rise_set(a(1), a(2), a(3), a(4), de, err); call events(de, got, n)
    case ('moon_rise_set')
      call sky_moon_rise_set(a(1), a(2), a(3), a(4), de, err); call events(de, got, n)
    case ('twilight')
      call sky_twilight(a(1), a(2), a(3), a(4), int(a(5), c_int32_t), de, err); call events(de, got, n)
    case ('rise_transit_set')
      state = sky_body_state(a(5), a(6), a(7))
      call sky_rise_transit_set(a(1), a(2), a(3), a(4), body_callback, c_loc(state), de, err)
      call events(de, got, n)
    case default
      known = .false.
    end select
    k = err%code
    if (k /= 0 .and. trim(field) /= '-') then
      if (trim(err%field) /= trim(field)) then
        write (*, '(4a)') name, ': field ', trim(err%field), ' /= ' // trim(field)
        k = -1
      end if
    end if
  end subroutine dispatch

end program test_replay
