!> Flash of a methane and n-butane mixture at 250 K and 3 MPa with the Peng-Robinson equation.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_cubiceos
  implicit none

  type(rm_cubiceos_component), target :: comps(2)
  type(rm_cubiceos_mixture) :: mixture
  type(rm_cubiceos_flash) :: flash
  type(rm_cubiceos_error_detail) :: detail
  real(c_double) :: z(2), x(2), y(2), k
  integer(c_int32_t) :: stat

  comps(1) = rm_cubiceos_component(190.564_c_double, 4.5992e6_c_double, 0.01142_c_double)
  comps(2) = rm_cubiceos_component(425.125_c_double, 3.796e6_c_double, 0.201_c_double)
  mixture = cubiceos_mixture_of(comps, CUBICEOS_FAMILY_PR)
  z = [0.4_c_double, 0.6_c_double]

  stat = cubiceos_pt_flash(mixture, z, 250.0_c_double, 3.0e6_c_double, x, y, flash)
  if (stat /= CUBICEOS_OK) stop 1
  print "(a, f8.5)", "vapor fraction ", flash%v
  print "(a, f8.5)", "methane in the liquid ", x(1)
  print "(a, f8.5)", "methane in the gas ", y(1)

  ! A negative temperature is rejected. The program continues.
  stat = cubiceos_wilson_k(comps(1), -1.0_c_double, 3.0e6_c_double, k, detail)
  print "(a, a, a, a)", "error: ", cubiceos_error_kind_name(stat), ", input ", &
    cubiceos_text(detail%field)
end program example
