! Batch calls against the scalar calls: same bits for lengths 0, 1, 64 and 65, and one invalid element.
program test_batch
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan, ieee_value, ieee_positive_inf
  use ricemath_sky
  implicit none
  integer :: failures = 0
  integer, parameter :: lengths(4) = [0, 1, 64, 65]
  integer :: kind_id, k

  do kind_id = 1, 5
    do k = 1, 4
      call check_length(kind_id, lengths(k))
    end do
    call check_invalid(kind_id)
  end do
  if (failures /= 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' check(s)'
    stop 1
  end if
  print '(a)', 'batch: all checks passed'

contains

  ! Scalar result of call kind_id for element x, y.
  function scalar_call(kind_id, x, y) result(value)
    integer, intent(in) :: kind_id
    real(c_double), intent(in) :: x, y
    real(c_double) :: value
    type(sky_error) :: err
    value = 0.0_c_double
    select case (kind_id)
    case (1); call sky_mean_obliquity(x, value, err)
    case (2); call sky_greenwich_mean_sidereal_time(x, value, err)
    case (3); call sky_illuminated_fraction(x, value, err)
    case (4); call sky_tt_from_ut1(x, y, value, err)
    case default; call sky_ut1_from_tt(x, y, value, err)
    end select
  end function scalar_call

  subroutine batch_call(kind_id, a, b, out, err)
    integer, intent(in) :: kind_id
    real(c_double), intent(in) :: a(:), b(:)
    real(c_double), intent(out) :: out(:)
    type(sky_error), intent(out) :: err
    select case (kind_id)
    case (1); call sky_mean_obliquity_batch(a, out, err)
    case (2); call sky_greenwich_mean_sidereal_time_batch(a, out, err)
    case (3); call sky_illuminated_fraction_batch(a, out, err)
    case (4); call sky_tt_from_ut1_batch(a, b, out, err)
    case default; call sky_ut1_from_tt_batch(a, b, out, err)
    end select
  end subroutine batch_call

  function same_bits(x, y) result(same)
    real(c_double), intent(in) :: x, y
    logical :: same
    same = transfer(x, 0_c_int64_t) == transfer(y, 0_c_int64_t)
  end function same_bits

  ! Given valid inputs, when the batch runs, then each result has the bits of the scalar call.
  subroutine check_length(kind_id, n)
    integer, intent(in) :: kind_id, n
    real(c_double) :: a(n), b(n), out(n)
    type(sky_error) :: err
    integer :: i
    do i = 1, n
      a(i) = merge(0.5_c_double, 2451545.0_c_double, kind_id == 3) + 0.01_c_double * i
      b(i) = 69.0_c_double + 0.001_c_double * i
    end do
    call batch_call(kind_id, a, b, out, err)
    call expect(err%code == 0, 'no error')
    do i = 1, n
      call expect(same_bits(out(i), scalar_call(kind_id, a(i), b(i))), 'bits equal')
    end do
  end subroutine check_length

  ! Given one invalid element, then it is NaN, err%index names it and the others keep scalar bits.
  subroutine check_invalid(kind_id)
    integer, intent(in) :: kind_id
    real(c_double) :: a(5), b(5), out(5)
    type(sky_error) :: err
    integer :: i
    do i = 1, 5
      a(i) = merge(0.5_c_double, 2451545.0_c_double, kind_id == 3) + 0.01_c_double * i
      b(i) = 69.0_c_double + 0.001_c_double * i
    end do
    a(4) = ieee_value(1.0_c_double, ieee_positive_inf)
    call batch_call(kind_id, a, b, out, err)
    call expect(err%code /= 0, 'error reported')
    call expect(err%index == 4, 'index of the first invalid element')
    call expect(ieee_is_nan(out(4)), 'invalid element is NaN')
    do i = 1, 5
      if (i /= 4) call expect(same_bits(out(i), scalar_call(kind_id, a(i), b(i))), 'valid element bits')
    end do
  end subroutine check_invalid

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine expect

end program test_batch
