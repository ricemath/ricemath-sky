! Numbers with an uncertainty: the measured type, the result type, the note text and the
! interfaces to the C functions with the ending _propagate. A plain call does not use this module.
! Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0.
module ricemath_sky_u
  use, intrinsic :: iso_c_binding
  use ricemath_sky_c, only: c_error_detail
  implicit none
  private
  public :: measured, sky_measured_result, sky_note_text, sky_u_fill, sky_u_corr
  public :: SKY_NOTE_NONE, SKY_NOTE_NEAR_LIMIT, SKY_NOTE_UNAVAILABLE
  public :: c_julian_day_propagate, c_delta_t_propagate, c_sun_position_propagate
  public :: c_moon_illumination_propagate, c_illuminated_fraction_propagate
  public :: c_angular_separation_propagate

  integer, parameter :: SKY_NOTE_NONE = 0
  integer, parameter :: SKY_NOTE_NEAR_LIMIT = 1
  integer, parameter :: SKY_NOTE_UNAVAILABLE = 2

  ! One input: a value and its standard deviation (same unit as the value).
  type :: measured
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
  end type measured

  ! One output. gradient(i) is the partial derivative with respect to input i (in call order).
  ! note is 0, 1 (near_limit) or 2 (unavailable); note_input names the input of a near_limit note.
  type :: sky_measured_result
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
    real(c_double) :: gradient(4) = 0.0_c_double
    integer :: n_inputs = 0
    integer :: note = 0
    character(len=32) :: note_input = ' '
  end type sky_measured_result

  interface
    function c_julian_day_propagate(year, month, value, std_dev, corr, out_value, out_std_dev, &
        out_note, out_grad, detail) bind(C, name="rm_sky_julian_day_propagate") result(code)
      import
      integer(c_int32_t), value :: year
      integer(c_int32_t), value :: month
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_julian_day_propagate
    function c_delta_t_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_note, out_grad, detail) bind(C, name="rm_sky_delta_t_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_delta_t_propagate
    function c_sun_position_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_note, out_grad, detail) bind(C, name="rm_sky_sun_position_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_sun_position_propagate
    function c_moon_illumination_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_note, out_grad, detail) bind(C, name="rm_sky_moon_illumination_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_moon_illumination_propagate
    function c_illuminated_fraction_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_note, out_grad, detail) bind(C, name="rm_sky_illuminated_fraction_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_illuminated_fraction_propagate
    function c_angular_separation_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_note, out_grad, detail) bind(C, name="rm_sky_angular_separation_propagate") result(code)
      import
      real(c_double), intent(in) :: value(*)
      real(c_double), intent(in) :: std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(out) :: out_value(*)
      real(c_double), intent(out) :: out_std_dev(*)
      integer(c_int32_t), intent(out) :: out_note(*)
      real(c_double), intent(out) :: out_grad(*)
      type(c_error_detail), intent(inout) :: detail
      integer(c_int32_t) :: code
    end function c_angular_separation_propagate
  end interface

contains

  ! Row-major copy of the optional correlation matrix; the pointer is null when it is absent
  ! (the C library then uses the identity).
  subroutine sky_u_corr(n, corr, buf, ptr)
    integer, intent(in) :: n
    real(c_double), intent(in), optional :: corr(:, :)
    real(c_double), intent(out), target :: buf(n * n)
    type(c_ptr), intent(out) :: ptr
    integer :: i, j
    ptr = c_null_ptr
    buf = 0.0_c_double
    if (.not. present(corr)) return
    do i = 1, n
      do j = 1, n
        buf((i - 1) * n + j) = corr(i, j)
      end do
    end do
    ptr = c_loc(buf)
  end subroutine sky_u_corr

  ! Copy the C buffers into the results. names(i) is the name of input i; grad is row-major
  ! (output, input).
  subroutine sky_u_fill(n, m, names, ov, os, onote, grad, out)
    integer, intent(in) :: n, m
    character(len=*), intent(in) :: names(n)
    real(c_double), intent(in) :: ov(m), os(m), grad(m * n)
    integer(c_int32_t), intent(in) :: onote(m)
    type(sky_measured_result), intent(out) :: out(m)
    integer :: k, i, pos
    do k = 1, m
      out(k)%value = ov(k)
      out(k)%std_dev = os(k)
      out(k)%n_inputs = n
      out(k)%gradient = 0.0_c_double
      do i = 1, n
        out(k)%gradient(i) = grad((k - 1) * n + i)
      end do
      out(k)%note = int(iand(onote(k), 255_c_int32_t))
      out(k)%note_input = ' '
      pos = int(onote(k) / 256)
      if (out(k)%note == SKY_NOTE_NEAR_LIMIT .and. pos >= 1 .and. pos <= n) then
        out(k)%note_input = names(pos)
      end if
    end do
  end subroutine sky_u_fill

  ! The text of the note: empty, "near_limit: <input>" or "unavailable: <reason>".
  function sky_note_text(r) result(text)
    type(sky_measured_result), intent(in) :: r
    character(len=:), allocatable :: text
    select case (r%note)
    case (SKY_NOTE_NEAR_LIMIT)
      if (len_trim(r%note_input) > 0) then
        text = 'near_limit: ' // trim(r%note_input)
      else
        text = 'near_limit: a seam is near'
      end if
    case (SKY_NOTE_UNAVAILABLE)
      text = 'unavailable: no single slope, value and std_dev are NaN'
    case default
      text = ''
    end select
  end function sky_note_text

end module ricemath_sky_u
