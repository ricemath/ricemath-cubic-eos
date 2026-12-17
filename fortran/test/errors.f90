!> Input that the C library rejects gives a status; the program goes on.
program errors
  use, intrinsic :: iso_c_binding
  use ricemath_cubiceos
  implicit none

  type(rm_cubiceos_component), target :: comps(2)
  type(rm_cubiceos_component) :: none(0)
  type(rm_cubiceos_mixture) :: mixture
  type(rm_cubiceos_error_detail) :: detail
  real(c_double) :: z(2), short(1), x(2), value
  integer(c_int32_t) :: stat
  integer :: failures = 0

  comps(1) = rm_cubiceos_component(190.564_c_double, 4.5992e6_c_double, 0.01142_c_double)
  comps(2) = rm_cubiceos_component(425.125_c_double, 3.796e6_c_double, 0.201_c_double)
  z = 0.5_c_double
  short = 1.0_c_double
  value = 7.0_c_double

  ! A bad value: status, field name, and the output keeps its old value.
  stat = cubiceos_pure_a(CUBICEOS_FAMILY_PR, comps(1), -1.0_c_double, value, detail)
  call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "negative temperature")
  call expect(cubiceos_text(detail%field) == "t", "field name")
  call expect(len(cubiceos_text(detail%reason)) > 0, "reason")
  call expect(value == 7.0_c_double, "output unchanged")

  ! The detail argument may be left out.
  stat = cubiceos_omega_a(99_c_int32_t, value)
  call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "unknown family")

  ! Arrays of the wrong length.
  stat = cubiceos_rachford_rice(z, short, value)
  call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "short k")
  mixture = cubiceos_mixture_of(comps, CUBICEOS_FAMILY_PR)
  stat = cubiceos_phase_compositions(z, z, 0.5_c_double, x, short)
  call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "short y")
  stat = cubiceos_ln_phi(mixture, z, 300.0_c_double, 1.0e5_c_double, 1.0_c_double, short)
  call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "short output")

  ! A mixture with no components.
  mixture = cubiceos_mixture_of(none, CUBICEOS_FAMILY_PR)
  stat = cubiceos_mixture_check(mixture)
  call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "no components")

  call expect(cubiceos_error_kind_name(CUBICEOS_INVALID_INPUT) == "invalid_input", "kind name")
  call expect(len(cubiceos_version()) > 0, "version")

  print *, "errors: failures ", failures
  if (failures > 0) error stop 1

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what

    if (.not. ok) then
      failures = failures + 1
      print *, "failed: ", what
    end if
  end subroutine expect

end program errors
