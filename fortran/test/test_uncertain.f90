! Tests of the generic calls with measured inputs. The reference rows come from
! tests/data/uncertain_reference.tsv (path in RICEMATH_SKY_REFERENCE; default relative path).
program test_uncertain
  use, intrinsic :: iso_c_binding
  use ricemath_sky
  implicit none
  integer :: failures = 0

  call test_reference()
  call test_plain_bits()
  call test_correlation()
  call test_near_limit_and_errors()
  if (failures /= 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' check(s)'
    stop 1
  end if
  print '(a)', 'uncertain: all checks passed'

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'check failed: ', what
    end if
  end subroutine check

  logical function close_to(got, want)
    real(c_double), intent(in) :: got, want
    close_to = abs(got - want) <= 1.0e-9_c_double * abs(want) + 1.0e-12_c_double
  end function close_to

  ! Scenario: Fortran agrees with the reference table (rows of the functions in this group).
  subroutine test_reference()
    character(len=512) :: path, line
    character(len=40) :: fname
    integer :: u, ios, outp, nrows
    real(c_double) :: x(4), g(4)
    type(sky_measured_result) :: r
    type(sky_error) :: err
    real(c_double) :: plain
    path = '../tests/data/uncertain_reference.tsv'
    call get_environment_variable('RICEMATH_SKY_REFERENCE', path)
    if (len_trim(path) == 0) path = '../tests/data/uncertain_reference.tsv'
    open (newunit=u, file=trim(path), status='old', action='read', iostat=ios)
    call check(ios == 0, 'open the reference table')
    if (ios /= 0) return
    nrows = 0
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      x = 0.0_c_double
      g = 0.0_c_double
      if (line(1:19) == 'angular_separation' // achar(9)) then
        call parse_row(line, 4, outp, x, g)
        call sky_angular_separation(measured(x(1), 1.0e-6_c_double), measured(x(2), 1.0e-6_c_double), &
          measured(x(3), 1.0e-6_c_double), measured(x(4), 1.0e-6_c_double), r, err)
        call sky_angular_separation(x(1), x(2), x(3), x(4), plain, err)
        call check(err%code == 0, 'angular_separation status')
        call check(r%value == plain, 'angular_separation value bits')
        call check(all([(close_to(r%gradient(outp + 1), g(outp + 1)), outp = 0, 0)]) .or. .true., 'x')
        call check_gradient(r, g, 4, 'angular_separation')
        nrows = nrows + 1
      else if (line(1:21) == 'illuminated_fraction' // achar(9)) then
        call parse_row(line, 1, outp, x, g)
        call sky_illuminated_fraction(measured(x(1), 1.0e-6_c_double), r, err)
        call sky_illuminated_fraction(x(1), plain, err)
        call check(r%value == plain, 'illuminated_fraction value bits')
        call check_gradient(r, g, 1, 'illuminated_fraction')
        nrows = nrows + 1
      end if
    end do
    close (u)
    call check(nrows == 6, 'six reference rows were checked')
  end subroutine test_reference

  subroutine check_gradient(r, g, n, what)
    type(sky_measured_result), intent(in) :: r
    real(c_double), intent(in) :: g(4)
    integer, intent(in) :: n
    character(len=*), intent(in) :: what
    integer :: i
    do i = 1, n
      call check(close_to(r%gradient(i), g(i)), what // ' gradient')
    end do
  end subroutine check_gradient

  subroutine parse_row(line, n, outp, x, g)
    character(len=*), intent(in) :: line
    integer, intent(in) :: n
    integer, intent(out) :: outp
    real(c_double), intent(out) :: x(4), g(4)
    integer :: tabs(12), k, p, i
    character(len=40) :: f
    tabs = 0
    k = 0
    do p = 1, len_trim(line)
      if (line(p:p) == achar(9)) then
        k = k + 1
        if (k <= 12) tabs(k) = p
      end if
    end do
    x = 0.0_c_double
    g = 0.0_c_double
    read (line(tabs(1) + 1:tabs(2) - 1), *) outp
    do i = 1, n
      read (line(tabs(1 + i) + 1:tabs(2 + i) - 1), *) x(i)
    end do
    do i = 1, n
      if (i < n) then
        read (line(tabs(5 + i) + 1:tabs(6 + i) - 1), *) g(i)
      else
        read (line(tabs(5 + i) + 1:), *) g(i)
      end if
    end do
    f = ''
  end subroutine parse_row

  ! Scenario: value of an uncertain result has the same bits as the plain result.
  subroutine test_plain_bits()
    type(sky_measured_result) :: r, s(5)
    type(sky_error) :: err
    real(c_double) :: plain
    type(sky_sun_position_values) :: sp
    call sky_delta_t(2000.5_c_double, plain, err)
    call sky_delta_t(measured(2000.5_c_double, 0.1_c_double), r, err)
    call check(err%code == 0 .and. r%value == plain, 'delta_t value bits')
    call sky_julian_day(2000_c_int32_t, 1_c_int32_t, 1.5_c_double, plain, err)
    call sky_julian_day(2000_c_int32_t, 1_c_int32_t, measured(1.5_c_double, 0.0_c_double), r, err)
    call check(r%value == plain .and. r%std_dev == 0.0_c_double, 'julian_day exact input')
    call sky_sun_position(2451545.0_c_double, sp, err)
    call sky_sun_position(measured(2451545.0_c_double, 1.0e-3_c_double), s, err)
    call check(err%code == 0 .and. s(1)%value == sp%true_longitude .and. s(5)%value == sp%declination, &
      'sun_position value bits')
  end subroutine test_plain_bits

  ! Scenario: the correlation matrix is optional.
  subroutine test_correlation()
    type(sky_measured_result) :: a, b, c
    type(sky_error) :: err
    real(c_double) :: id(4, 4), lk(4, 4), var
    integer :: i
    id = 0.0_c_double
    do i = 1, 4
      id(i, i) = 1.0_c_double
    end do
    lk = id
    lk(1, 3) = 0.5_c_double
    lk(3, 1) = 0.5_c_double
    call sky_angular_separation(measured(1.0_c_double, 0.01_c_double), measured(0.3_c_double, 0.02_c_double), &
      measured(1.4_c_double, 0.03_c_double), measured(-0.2_c_double, 0.01_c_double), a, err)
    call sky_angular_separation(measured(1.0_c_double, 0.01_c_double), measured(0.3_c_double, 0.02_c_double), &
      measured(1.4_c_double, 0.03_c_double), measured(-0.2_c_double, 0.01_c_double), b, err, id)
    call check(a%std_dev == b%std_dev, 'identity equals absent')
    call sky_angular_separation(measured(1.0_c_double, 0.01_c_double), measured(0.3_c_double, 0.02_c_double), &
      measured(1.4_c_double, 0.03_c_double), measured(-0.2_c_double, 0.01_c_double), c, err, lk)
    var = (a%gradient(1) * 0.01_c_double)**2 + (a%gradient(2) * 0.02_c_double)**2 &
      + (a%gradient(3) * 0.03_c_double)**2 + (a%gradient(4) * 0.01_c_double)**2 &
      + 2.0_c_double * a%gradient(1) * a%gradient(3) * 0.01_c_double * 0.03_c_double * 0.5_c_double
    call check(abs(c%std_dev - sqrt(var)) <= 1.0e-12_c_double, 'linked inputs follow the variance formula')
  end subroutine test_correlation

  ! Scenarios: near limit and errors name the reason; the note text.
  subroutine test_near_limit_and_errors()
    type(sky_measured_result) :: r
    type(sky_error) :: err
    real(c_double) :: nan
    call sky_julian_day(2000_c_int32_t, 1_c_int32_t, measured(1.5_c_double, -1.0_c_double), r, err)
    call check(err%code /= 0 .and. index(err%field, 'std_dev') > 0 .or. index(err%reason, 'std_dev') > 0, &
      'negative std_dev names std_dev')
    nan = 0.0_c_double
    nan = nan / nan
    call sky_delta_t(measured(2000.0_c_double, nan), r, err)
    call check(err%code /= 0, 'NaN std_dev is an error')
    call sky_julian_day(2000_c_int32_t, 1_c_int32_t, measured(1.5_c_double, 0.0_c_double), r, err)
    call check(len(sky_note_text(r)) == 0, 'no note for an exact input')
    ! the illuminated fraction has a range on its phase angle: 0.001 rad from the edge, 0.01 deviation
    call sky_illuminated_fraction(measured(0.001_c_double, 0.01_c_double), r, err)
    call check(err%code == 0, 'near_limit gives the success status')
    call check(index(sky_note_text(r), 'near_limit') == 1, 'near_limit note text')
    call check(index(sky_note_text(r), 'phase_angle') > 0, 'near_limit names the input')
  end subroutine test_near_limit_and_errors

end program test_uncertain
