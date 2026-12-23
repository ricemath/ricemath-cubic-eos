!> Fortran interface to the C library of ricemath-cubic-eos (capi/include/ricemath_cubiceos.h).
!> Each function returns a status: 0 (CUBICEOS_OK) or an error code. No function stops the program.
module ricemath_cubiceos
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer(c_int32_t), parameter, public :: CUBICEOS_OK = 0
  integer(c_int32_t), parameter, public :: CUBICEOS_INVALID_INPUT = 1
  integer(c_int32_t), parameter, public :: CUBICEOS_NO_VALUE = 2
  integer(c_int32_t), parameter, public :: CUBICEOS_NO_CONVERGENCE = 3
  integer(c_int32_t), parameter, public :: CUBICEOS_NULL_POINTER = 4
  integer(c_int32_t), parameter, public :: CUBICEOS_PANIC = 5
  integer(c_int32_t), parameter, public :: CUBICEOS_UNKNOWN_ERROR = 6
  integer(c_int32_t), parameter, public :: CUBICEOS_FAMILY_VAN_DER_WAALS = 0
  integer(c_int32_t), parameter, public :: CUBICEOS_FAMILY_SRK = 1
  integer(c_int32_t), parameter, public :: CUBICEOS_FAMILY_PR = 2
  integer(c_int32_t), parameter, public :: CUBICEOS_FAMILY_PR78 = 3
  integer(c_int32_t), parameter, public :: CUBICEOS_PHASE_LIQUID = 0
  integer(c_int32_t), parameter, public :: CUBICEOS_PHASE_VAPOR = 1
  integer(c_int32_t), parameter, public :: CUBICEOS_PHASE_STABLE = 2
  integer(c_int32_t), parameter, public :: CUBICEOS_FLASH_LIQUID = 0
  integer(c_int32_t), parameter, public :: CUBICEOS_FLASH_VAPOR = 1
  integer(c_int32_t), parameter, public :: CUBICEOS_FLASH_TWO_PHASE = 2
  integer(c_int32_t), parameter, public :: CUBICEOS_FLASH_SINGLE = 3
  integer(c_int32_t), parameter, public :: CUBICEOS_FLASH_UNKNOWN = -1
  integer(c_int32_t), parameter, public :: CUBICEOS_DETAIL_EXPECTED = 1
  integer(c_int32_t), parameter, public :: CUBICEOS_DETAIL_FOUND = 2
  integer(c_int32_t), parameter, public :: CUBICEOS_DETAIL_INDEX = 4
  integer(c_int32_t), parameter, public :: CUBICEOS_DETAIL_EXPECTED_VALUE = 8
  integer(c_int32_t), parameter, public :: CUBICEOS_DETAIL_FOUND_VALUE = 16
  integer, parameter, public :: CUBICEOS_MAX_COMPONENTS = 64
  integer, parameter, public :: CUBICEOS_MIX_WORK = 3
  real(c_double), parameter, public :: CUBICEOS_GAS_CONSTANT = 8.31446261815324_c_double

  type, bind(c), public :: rm_cubiceos_component
    real(c_double) :: tc
    real(c_double) :: pc
    real(c_double) :: omega
  end type rm_cubiceos_component
  type, bind(c), public :: rm_cubiceos_component_f32
    real(c_float) :: tc
    real(c_float) :: pc
    real(c_float) :: omega
  end type rm_cubiceos_component_f32
  type, bind(c), public :: rm_cubiceos_mixture
    type(c_ptr) :: comps
    integer(c_size_t) :: comps_len
    type(c_ptr) :: kij
    integer(c_size_t) :: kij_len
    integer(c_int32_t) :: family
  end type rm_cubiceos_mixture
  type, bind(c), public :: rm_cubiceos_mixture_f32
    type(c_ptr) :: comps
    integer(c_size_t) :: comps_len
    type(c_ptr) :: kij
    integer(c_size_t) :: kij_len
    integer(c_int32_t) :: family
  end type rm_cubiceos_mixture_f32
  type, bind(c), public :: rm_cubiceos_mix_params
    real(c_double) :: a
    real(c_double) :: b
    real(c_double) :: da_dt
  end type rm_cubiceos_mix_params
  type, bind(c), public :: rm_cubiceos_mix_params_f32
    real(c_float) :: a
    real(c_float) :: b
    real(c_float) :: da_dt
  end type rm_cubiceos_mix_params_f32
  type, bind(c), public :: rm_cubiceos_reduced_values
    real(c_double) :: a
    real(c_double) :: b
  end type rm_cubiceos_reduced_values
  type, bind(c), public :: rm_cubiceos_reduced_values_f32
    real(c_float) :: a
    real(c_float) :: b
  end type rm_cubiceos_reduced_values_f32
  type, bind(c), public :: rm_cubiceos_roots
    integer(c_size_t) :: count
    real(c_double) :: z(3)
  end type rm_cubiceos_roots
  type, bind(c), public :: rm_cubiceos_roots_f32
    integer(c_size_t) :: count
    real(c_float) :: z(3)
  end type rm_cubiceos_roots_f32
  type, bind(c), public :: rm_cubiceos_flash
    real(c_double) :: v
    real(c_double) :: z_liquid
    real(c_double) :: z_vapor
    integer(c_int32_t) :: phase
    integer(c_int32_t) :: iterations
  end type rm_cubiceos_flash
  type, bind(c), public :: rm_cubiceos_flash_f32
    real(c_float) :: v
    real(c_float) :: z_liquid
    real(c_float) :: z_vapor
    integer(c_int32_t) :: phase
    integer(c_int32_t) :: iterations
  end type rm_cubiceos_flash_f32
  type, bind(c), public :: rm_cubiceos_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type rm_cubiceos_error_detail

  public :: cubiceos_ln_phi
  public :: cubiceos_ln_phi_f32
  public :: cubiceos_residual_enthalpy
  public :: cubiceos_residual_enthalpy_f32
  public :: cubiceos_residual_entropy
  public :: cubiceos_residual_entropy_f32
  public :: cubiceos_residual_gibbs
  public :: cubiceos_residual_gibbs_f32
  public :: cubiceos_pressure
  public :: cubiceos_pressure_f32
  public :: cubiceos_phase_compositions
  public :: cubiceos_phase_compositions_f32
  public :: cubiceos_tangent_plane_distance
  public :: cubiceos_tangent_plane_distance_f32
  public :: cubiceos_stability_test
  public :: cubiceos_stability_test_f32
  public :: cubiceos_pt_flash
  public :: cubiceos_pt_flash_f32
  public :: cubiceos_mixture_check
  public :: cubiceos_mixture_check_f32
  public :: cubiceos_mixture_params
  public :: cubiceos_mixture_params_f32
  public :: cubiceos_reduced
  public :: cubiceos_reduced_f32
  public :: cubiceos_z_roots
  public :: cubiceos_z_roots_f32
  public :: cubiceos_z_phase
  public :: cubiceos_z_phase_f32
  public :: cubiceos_rachford_rice
  public :: cubiceos_rachford_rice_f32
  public :: cubiceos_omega_a
  public :: cubiceos_omega_a_f32
  public :: cubiceos_omega_b
  public :: cubiceos_omega_b_f32
  public :: cubiceos_m_factor
  public :: cubiceos_m_factor_f32
  public :: cubiceos_alpha
  public :: cubiceos_alpha_f32
  public :: cubiceos_pure_a
  public :: cubiceos_pure_a_f32
  public :: cubiceos_pure_da_dt
  public :: cubiceos_pure_da_dt_f32
  public :: cubiceos_pure_b
  public :: cubiceos_pure_b_f32
  public :: cubiceos_wilson_k
  public :: cubiceos_wilson_k_f32
  public :: cubiceos_wilson_ln_k
  public :: cubiceos_wilson_ln_k_f32
  public :: cubiceos_wilson_pressure
  public :: cubiceos_wilson_pressure_f32
  public :: cubiceos_translated_volume
  public :: cubiceos_translated_volume_f32
  public :: cubiceos_ln_phi_shift
  public :: cubiceos_ln_phi_shift_f32
  public :: cubiceos_mixture_d2a_dt2
  public :: cubiceos_mixture_d2a_dt2_f32
  public :: cubiceos_wilson_bubble_pressure
  public :: cubiceos_wilson_bubble_pressure_f32
  public :: cubiceos_wilson_dew_pressure
  public :: cubiceos_wilson_dew_pressure_f32
  public :: cubiceos_wilson_bubble_temperature
  public :: cubiceos_wilson_bubble_temperature_f32
  public :: cubiceos_wilson_dew_temperature
  public :: cubiceos_wilson_dew_temperature_f32
  public :: cubiceos_wilson_vapor_fraction
  public :: cubiceos_wilson_vapor_fraction_f32
  public :: cubiceos_wilson_flash
  public :: cubiceos_wilson_flash_f32
  public :: cubiceos_saturation_pressure
  public :: cubiceos_saturation_pressure_f32
  public :: cubiceos_saturation_z
  public :: cubiceos_saturation_z_f32
  public :: cubiceos_saturation_temperature
  public :: cubiceos_saturation_temperature_f32
  public :: cubiceos_bubble_pressure
  public :: cubiceos_bubble_pressure_f32
  public :: cubiceos_dew_pressure
  public :: cubiceos_dew_pressure_f32
  public :: cubiceos_mixture_of
  public :: cubiceos_mixture_of_f32
  public :: cubiceos_error_kind
  public :: cubiceos_error_kind_name
  public :: cubiceos_version
  public :: cubiceos_text

  interface
    function c_cubiceos_ln_phi(mixture, x, x_len, t, p, z, out, out_len, detail) &
        bind(c, name="rm_cubiceos_ln_phi") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), value :: z
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi
    function c_cubiceos_ln_phi_f32(mixture, x, x_len, t, p, z, out, out_len, detail) &
        bind(c, name="rm_cubiceos_ln_phi_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), value :: z
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi_f32
    function c_cubiceos_residual_enthalpy(mixture, x, x_len, t, p, z, out, detail) &
        bind(c, name="rm_cubiceos_residual_enthalpy") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), value :: z
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_residual_enthalpy
    function c_cubiceos_residual_enthalpy_f32(mixture, x, x_len, t, p, z, out, detail) &
        bind(c, name="rm_cubiceos_residual_enthalpy_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), value :: z
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_residual_enthalpy_f32
    function c_cubiceos_residual_entropy(mixture, x, x_len, t, p, z, out, detail) &
        bind(c, name="rm_cubiceos_residual_entropy") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), value :: z
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_residual_entropy
    function c_cubiceos_residual_entropy_f32(mixture, x, x_len, t, p, z, out, detail) &
        bind(c, name="rm_cubiceos_residual_entropy_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), value :: z
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_residual_entropy_f32
    function c_cubiceos_residual_gibbs(mixture, x, x_len, t, p, z, out, detail) &
        bind(c, name="rm_cubiceos_residual_gibbs") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), value :: z
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_residual_gibbs
    function c_cubiceos_residual_gibbs_f32(mixture, x, x_len, t, p, z, out, detail) &
        bind(c, name="rm_cubiceos_residual_gibbs_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), value :: z
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_residual_gibbs_f32
    function c_cubiceos_pressure(mixture, x, x_len, t, v, out, detail) &
        bind(c, name="rm_cubiceos_pressure") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: v
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pressure
    function c_cubiceos_pressure_f32(mixture, x, x_len, t, v, out, detail) &
        bind(c, name="rm_cubiceos_pressure_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: v
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pressure_f32
    function c_cubiceos_phase_compositions(z, z_len, k, k_len, v, x, y, xy_len, detail) &
        bind(c, name="rm_cubiceos_phase_compositions") result(stat)
      import
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), intent(in) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_double), value :: v
      real(c_double), intent(inout) :: x(*)
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_phase_compositions
    function c_cubiceos_phase_compositions_f32(z, z_len, k, k_len, v, x, y, xy_len, detail) &
        bind(c, name="rm_cubiceos_phase_compositions_f32") result(stat)
      import
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), intent(in) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_float), value :: v
      real(c_float), intent(inout) :: x(*)
      real(c_float), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_phase_compositions_f32
    function c_cubiceos_tangent_plane_distance(mixture, z, z_len, w, w_len, t, p, out, &
        detail) bind(c, name="rm_cubiceos_tangent_plane_distance") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), intent(in) :: w(*)
      integer(c_size_t), value :: w_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_tangent_plane_distance
    function c_cubiceos_tangent_plane_distance_f32(mixture, z, z_len, w, w_len, t, p, &
        out, detail) bind(c, name="rm_cubiceos_tangent_plane_distance_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), intent(in) :: w(*)
      integer(c_size_t), value :: w_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_tangent_plane_distance_f32
    function c_cubiceos_stability_test(mixture, z, z_len, t, p, out, out_len, tm, detail) &
        bind(c, name="rm_cubiceos_stability_test") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: tm
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_stability_test
    function c_cubiceos_stability_test_f32(mixture, z, z_len, t, p, out, out_len, tm, &
        detail) bind(c, name="rm_cubiceos_stability_test_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_float), intent(inout) :: tm
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_stability_test_f32
    function c_cubiceos_pt_flash(mixture, z, z_len, t, p, x, y, xy_len, out, detail) &
        bind(c, name="rm_cubiceos_pt_flash") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: x(*)
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      type(rm_cubiceos_flash), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pt_flash
    function c_cubiceos_pt_flash_f32(mixture, z, z_len, t, p, x, y, xy_len, out, detail) &
        bind(c, name="rm_cubiceos_pt_flash_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: x(*)
      real(c_float), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      type(rm_cubiceos_flash_f32), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pt_flash_f32
    function c_cubiceos_mixture_check(mixture, detail) &
        bind(c, name="rm_cubiceos_mixture_check") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_check
    function c_cubiceos_mixture_check_f32(mixture, detail) &
        bind(c, name="rm_cubiceos_mixture_check_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_check_f32
    function c_cubiceos_mixture_params(mixture, x, x_len, t, work, work_len, out, detail) &
        bind(c, name="rm_cubiceos_mixture_params") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_cubiceos_mix_params), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_params
    function c_cubiceos_mixture_params_f32(mixture, x, x_len, t, work, work_len, out, &
        detail) bind(c, name="rm_cubiceos_mixture_params_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_cubiceos_mix_params_f32), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_params_f32
    function c_cubiceos_reduced(params, t, p, out, detail) &
        bind(c, name="rm_cubiceos_reduced") result(stat)
      import
      type(rm_cubiceos_mix_params), intent(in) :: params
      real(c_double), value :: t
      real(c_double), value :: p
      type(rm_cubiceos_reduced_values), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_reduced
    function c_cubiceos_reduced_f32(params, t, p, out, detail) &
        bind(c, name="rm_cubiceos_reduced_f32") result(stat)
      import
      type(rm_cubiceos_mix_params_f32), intent(in) :: params
      real(c_float), value :: t
      real(c_float), value :: p
      type(rm_cubiceos_reduced_values_f32), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_reduced_f32
    function c_cubiceos_z_roots(family, a, b, out, detail) &
        bind(c, name="rm_cubiceos_z_roots") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_cubiceos_roots), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_roots
    function c_cubiceos_z_roots_f32(family, a, b, out, detail) &
        bind(c, name="rm_cubiceos_z_roots_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_cubiceos_roots_f32), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_roots_f32
    function c_cubiceos_z_phase(family, a, b, phase, out, detail) &
        bind(c, name="rm_cubiceos_z_phase") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: a
      real(c_double), value :: b
      integer(c_int32_t), value :: phase
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_phase
    function c_cubiceos_z_phase_f32(family, a, b, phase, out, detail) &
        bind(c, name="rm_cubiceos_z_phase_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: a
      real(c_float), value :: b
      integer(c_int32_t), value :: phase
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_phase_f32
    function c_cubiceos_rachford_rice(z, z_len, k, k_len, out, detail) &
        bind(c, name="rm_cubiceos_rachford_rice") result(stat)
      import
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), intent(in) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_rachford_rice
    function c_cubiceos_rachford_rice_f32(z, z_len, k, k_len, out, detail) &
        bind(c, name="rm_cubiceos_rachford_rice_f32") result(stat)
      import
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), intent(in) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_rachford_rice_f32
    function c_cubiceos_omega_a(family, out, detail) &
        bind(c, name="rm_cubiceos_omega_a") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_omega_a
    function c_cubiceos_omega_a_f32(family, out, detail) &
        bind(c, name="rm_cubiceos_omega_a_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_omega_a_f32
    function c_cubiceos_omega_b(family, out, detail) &
        bind(c, name="rm_cubiceos_omega_b") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_omega_b
    function c_cubiceos_omega_b_f32(family, out, detail) &
        bind(c, name="rm_cubiceos_omega_b_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_omega_b_f32
    function c_cubiceos_m_factor(family, omega, out, detail) &
        bind(c, name="rm_cubiceos_m_factor") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: omega
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_m_factor
    function c_cubiceos_m_factor_f32(family, omega, out, detail) &
        bind(c, name="rm_cubiceos_m_factor_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: omega
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_m_factor_f32
    function c_cubiceos_alpha(family, omega, tr, out, detail) &
        bind(c, name="rm_cubiceos_alpha") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: omega
      real(c_double), value :: tr
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_alpha
    function c_cubiceos_alpha_f32(family, omega, tr, out, detail) &
        bind(c, name="rm_cubiceos_alpha_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: omega
      real(c_float), value :: tr
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_alpha_f32
    function c_cubiceos_pure_a(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_pure_a") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_a
    function c_cubiceos_pure_a_f32(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_pure_a_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_a_f32
    function c_cubiceos_pure_da_dt(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_pure_da_dt") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_da_dt
    function c_cubiceos_pure_da_dt_f32(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_pure_da_dt_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_da_dt_f32
    function c_cubiceos_pure_b(family, comp, out, detail) &
        bind(c, name="rm_cubiceos_pure_b") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_b
    function c_cubiceos_pure_b_f32(family, comp, out, detail) &
        bind(c, name="rm_cubiceos_pure_b_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_b_f32
    function c_cubiceos_wilson_k(comp, t, p, out, detail) &
        bind(c, name="rm_cubiceos_wilson_k") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_k
    function c_cubiceos_wilson_k_f32(comp, t, p, out, detail) &
        bind(c, name="rm_cubiceos_wilson_k_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_k_f32
    function c_cubiceos_wilson_ln_k(comp, t, p, out, detail) &
        bind(c, name="rm_cubiceos_wilson_ln_k") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_ln_k
    function c_cubiceos_wilson_ln_k_f32(comp, t, p, out, detail) &
        bind(c, name="rm_cubiceos_wilson_ln_k_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_ln_k_f32
    function c_cubiceos_wilson_pressure(comp, t, out, detail) &
        bind(c, name="rm_cubiceos_wilson_pressure") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_pressure
    function c_cubiceos_wilson_pressure_f32(comp, t, out, detail) &
        bind(c, name="rm_cubiceos_wilson_pressure_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_pressure_f32
    function c_cubiceos_translated_volume(x, x_len, c, c_len, v, out, detail) &
        bind(c, name="rm_cubiceos_translated_volume") result(stat)
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_double), value :: v
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_translated_volume
    function c_cubiceos_translated_volume_f32(x, x_len, c, c_len, v, out, detail) &
        bind(c, name="rm_cubiceos_translated_volume_f32") result(stat)
      import
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_float), value :: v
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_translated_volume_f32
    function c_cubiceos_ln_phi_shift(c, t, p, out, detail) &
        bind(c, name="rm_cubiceos_ln_phi_shift") result(stat)
      import
      real(c_double), value :: c
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi_shift
    function c_cubiceos_ln_phi_shift_f32(c, t, p, out, detail) &
        bind(c, name="rm_cubiceos_ln_phi_shift_f32") result(stat)
      import
      real(c_float), value :: c
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi_shift_f32
    function c_cubiceos_mixture_d2a_dt2(mixture, x, x_len, t, work, work_len, out, detail) &
        bind(c, name="rm_cubiceos_mixture_d2a_dt2") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_d2a_dt2
    function c_cubiceos_mixture_d2a_dt2_f32(mixture, x, x_len, t, work, work_len, out, &
        detail) bind(c, name="rm_cubiceos_mixture_d2a_dt2_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_d2a_dt2_f32
    function c_cubiceos_wilson_bubble_pressure(comps, comps_len, x, x_len, t, out, detail) &
        bind(c, name="rm_cubiceos_wilson_bubble_pressure") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_bubble_pressure
    function c_cubiceos_wilson_bubble_pressure_f32(comps, comps_len, x, x_len, t, out, &
        detail) bind(c, name="rm_cubiceos_wilson_bubble_pressure_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_bubble_pressure_f32
    function c_cubiceos_wilson_dew_pressure(comps, comps_len, y, y_len, t, out, detail) &
        bind(c, name="rm_cubiceos_wilson_dew_pressure") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_dew_pressure
    function c_cubiceos_wilson_dew_pressure_f32(comps, comps_len, y, y_len, t, out, detail) &
        bind(c, name="rm_cubiceos_wilson_dew_pressure_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_dew_pressure_f32
    function c_cubiceos_wilson_bubble_temperature(comps, comps_len, x, x_len, p, out, &
        detail) bind(c, name="rm_cubiceos_wilson_bubble_temperature") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_bubble_temperature
    function c_cubiceos_wilson_bubble_temperature_f32(comps, comps_len, x, x_len, p, out, &
        detail) bind(c, name="rm_cubiceos_wilson_bubble_temperature_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_bubble_temperature_f32
    function c_cubiceos_wilson_dew_temperature(comps, comps_len, y, y_len, p, out, detail) &
        bind(c, name="rm_cubiceos_wilson_dew_temperature") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_dew_temperature
    function c_cubiceos_wilson_dew_temperature_f32(comps, comps_len, y, y_len, p, out, &
        detail) bind(c, name="rm_cubiceos_wilson_dew_temperature_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_dew_temperature_f32
    function c_cubiceos_wilson_vapor_fraction(comps, comps_len, z, z_len, t, p, k, k_len, &
        out, detail) bind(c, name="rm_cubiceos_wilson_vapor_fraction") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_vapor_fraction
    function c_cubiceos_wilson_vapor_fraction_f32(comps, comps_len, z, z_len, t, p, k, &
        k_len, out, detail) bind(c, name="rm_cubiceos_wilson_vapor_fraction_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_vapor_fraction_f32
    function c_cubiceos_wilson_flash(comps, comps_len, z, z_len, t, p, k, x, y, xyk_len, &
        out, detail) bind(c, name="rm_cubiceos_wilson_flash") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: k(*)
      real(c_double), intent(inout) :: x(*)
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: xyk_len
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_flash
    function c_cubiceos_wilson_flash_f32(comps, comps_len, z, z_len, t, p, k, x, y, &
        xyk_len, out, detail) bind(c, name="rm_cubiceos_wilson_flash_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: k(*)
      real(c_float), intent(inout) :: x(*)
      real(c_float), intent(inout) :: y(*)
      integer(c_size_t), value :: xyk_len
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_flash_f32
    function c_cubiceos_saturation_pressure(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_saturation_pressure") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_pressure
    function c_cubiceos_saturation_pressure_f32(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_saturation_pressure_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_pressure_f32
    function c_cubiceos_saturation_z(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_saturation_z") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_z
    function c_cubiceos_saturation_z_f32(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_saturation_z_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_z_f32
    function c_cubiceos_saturation_temperature(family, comp, p, out, detail) &
        bind(c, name="rm_cubiceos_saturation_temperature") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_temperature
    function c_cubiceos_saturation_temperature_f32(family, comp, p, out, detail) &
        bind(c, name="rm_cubiceos_saturation_temperature_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_temperature_f32
    function c_cubiceos_bubble_pressure(mixture, x, x_len, t, y, y_len, out, detail) &
        bind(c, name="rm_cubiceos_bubble_pressure") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_bubble_pressure
    function c_cubiceos_bubble_pressure_f32(mixture, x, x_len, t, y, y_len, out, detail) &
        bind(c, name="rm_cubiceos_bubble_pressure_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_bubble_pressure_f32
    function c_cubiceos_dew_pressure(mixture, y, y_len, t, x, x_len, out, detail) &
        bind(c, name="rm_cubiceos_dew_pressure") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_dew_pressure
    function c_cubiceos_dew_pressure_f32(mixture, y, y_len, t, x, x_len, out, detail) &
        bind(c, name="rm_cubiceos_dew_pressure_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_dew_pressure_f32

    function c_error_kind(code) bind(c, name="rm_cubiceos_error_kind") result(kind)
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function c_error_kind
    function c_error_kind_name(code) bind(c, name="rm_cubiceos_error_kind_name") result(text)
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: text
    end function c_error_kind_name
    function c_version() bind(c, name="rm_cubiceos_version") result(text)
      import
      type(c_ptr) :: text
    end function c_version
    function c_strlen(text) bind(c, name="strlen") result(length)
      import
      type(c_ptr), value :: text
      integer(c_size_t) :: length
    end function c_strlen
    function c_cubiceos_alpha_derivs(form, f1, f2, f3, tc, t, out, detail) &
        bind(c, name="rm_cubiceos_alpha_derivs") result(stat)
      import
      integer(c_int32_t), value :: form
      real(c_double), value :: f1
      real(c_double), value :: f2
      real(c_double), value :: f3
      real(c_double), value :: tc
      real(c_double), value :: t
      real(c_double), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_alpha_derivs
    function c_cubiceos_pure_a_derivs(family, form, f1, f2, f3, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_pure_a_derivs") result(stat)
      import
      integer(c_int32_t), value :: family
      integer(c_int32_t), value :: form
      real(c_double), value :: f1
      real(c_double), value :: f2
      real(c_double), value :: f3
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_a_derivs
    function c_cubiceos_pressure_alpha(family, form, f1, f2, f3, comp, t, v, out, detail) &
        bind(c, name="rm_cubiceos_pressure_alpha") result(stat)
      import
      integer(c_int32_t), value :: family
      integer(c_int32_t), value :: form
      real(c_double), value :: f1
      real(c_double), value :: f2
      real(c_double), value :: f3
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), value :: v
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pressure_alpha
    function c_cubiceos_z_alpha(family, form, f1, f2, f3, comp, t, p, phase, out, detail) &
        bind(c, name="rm_cubiceos_z_alpha") result(stat)
      import
      integer(c_int32_t), value :: family
      integer(c_int32_t), value :: form
      real(c_double), value :: f1
      real(c_double), value :: f2
      real(c_double), value :: f3
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), value :: p
      integer(c_int32_t), value :: phase
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_alpha
    function c_cubiceos_ln_phi_alpha(family, form, f1, f2, f3, comp, t, p, phase, out, detail) &
        bind(c, name="rm_cubiceos_ln_phi_alpha") result(stat)
      import
      integer(c_int32_t), value :: family
      integer(c_int32_t), value :: form
      real(c_double), value :: f1
      real(c_double), value :: f2
      real(c_double), value :: f3
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), value :: p
      integer(c_int32_t), value :: phase
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi_alpha
    function c_cubiceos_mixture_pressure_alpha(mixture, forms, forms_len, x, x_len, t, v, out, detail) &
        bind(c, name="rm_cubiceos_mixture_pressure_alpha") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: forms(*)
      integer(c_size_t), value :: forms_len
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: v
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_pressure_alpha
    function c_cubiceos_mixture_z_alpha(mixture, forms, forms_len, x, x_len, t, p, phase, out, detail) &
        bind(c, name="rm_cubiceos_mixture_z_alpha") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: forms(*)
      integer(c_size_t), value :: forms_len
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: p
      integer(c_int32_t), value :: phase
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_z_alpha
    function c_cubiceos_mixture_ln_phi_alpha(mixture, forms, forms_len, x, x_len, t, p, phase, out, out_len, detail) &
        bind(c, name="rm_cubiceos_mixture_ln_phi_alpha") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: forms(*)
      integer(c_size_t), value :: forms_len
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: p
      integer(c_int32_t), value :: phase
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_ln_phi_alpha
    function c_cubiceos_ge_params(method, family, comps, comps_len, ka, kb, kc, k_len, x, x_len, t, ge, &
        ln_gamma, ln_gamma_len, out, detail) &
        bind(c, name="rm_cubiceos_ge_params") result(stat)
      import
      integer(c_int32_t), value :: method
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: ka(*)
      real(c_double), intent(in) :: kb(*)
      real(c_double), intent(in) :: kc(*)
      integer(c_size_t), value :: k_len
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: ge
      real(c_double), intent(in) :: ln_gamma(*)
      integer(c_size_t), value :: ln_gamma_len
      real(c_double), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ge_params
    function c_cubiceos_ge_ln_phi(method, family, comps, comps_len, ka, kb, kc, k_len, x, x_len, t, p, &
        phase, ge, ln_gamma, ln_gamma_len, out, out_len, detail) &
        bind(c, name="rm_cubiceos_ge_ln_phi") result(stat)
      import
      integer(c_int32_t), value :: method
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: ka(*)
      real(c_double), intent(in) :: kb(*)
      real(c_double), intent(in) :: kc(*)
      integer(c_size_t), value :: k_len
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: p
      integer(c_int32_t), value :: phase
      real(c_double), value :: ge
      real(c_double), intent(in) :: ln_gamma(*)
      integer(c_size_t), value :: ln_gamma_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ge_ln_phi
    function c_cubiceos_kij_value(n, ka, kb, kc, k_len, i, j, t, out, detail) &
        bind(c, name="rm_cubiceos_kij_value") result(stat)
      import
      integer(c_size_t), value :: n
      real(c_double), intent(in) :: ka(*)
      real(c_double), intent(in) :: kb(*)
      real(c_double), intent(in) :: kc(*)
      integer(c_size_t), value :: k_len
      integer(c_size_t), value :: i
      integer(c_size_t), value :: j
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_kij_value
    function c_cubiceos_pt_flash_stable(mixture, z, z_len, t, p, x, y, xy_len, out, detail) &
        bind(c, name="rm_cubiceos_pt_flash_stable") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: x(*)
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      type(rm_cubiceos_flash), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pt_flash_stable
    function c_cubiceos_alpha_derivs_f32(form, f1, f2, f3, tc, t, out, detail) &
        bind(c, name="rm_cubiceos_alpha_derivs_f32") result(stat)
      import
      integer(c_int32_t), value :: form
      real(c_float), value :: f1
      real(c_float), value :: f2
      real(c_float), value :: f3
      real(c_float), value :: tc
      real(c_float), value :: t
      real(c_float), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_alpha_derivs_f32
    function c_cubiceos_pure_a_derivs_f32(family, form, f1, f2, f3, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_pure_a_derivs_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      integer(c_int32_t), value :: form
      real(c_float), value :: f1
      real(c_float), value :: f2
      real(c_float), value :: f3
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_a_derivs_f32
    function c_cubiceos_pressure_alpha_f32(family, form, f1, f2, f3, comp, t, v, out, detail) &
        bind(c, name="rm_cubiceos_pressure_alpha_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      integer(c_int32_t), value :: form
      real(c_float), value :: f1
      real(c_float), value :: f2
      real(c_float), value :: f3
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), value :: v
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pressure_alpha_f32
    function c_cubiceos_z_alpha_f32(family, form, f1, f2, f3, comp, t, p, phase, out, detail) &
        bind(c, name="rm_cubiceos_z_alpha_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      integer(c_int32_t), value :: form
      real(c_float), value :: f1
      real(c_float), value :: f2
      real(c_float), value :: f3
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), value :: p
      integer(c_int32_t), value :: phase
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_alpha_f32
    function c_cubiceos_ln_phi_alpha_f32(family, form, f1, f2, f3, comp, t, p, phase, out, detail) &
        bind(c, name="rm_cubiceos_ln_phi_alpha_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      integer(c_int32_t), value :: form
      real(c_float), value :: f1
      real(c_float), value :: f2
      real(c_float), value :: f3
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), value :: p
      integer(c_int32_t), value :: phase
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi_alpha_f32
    function c_cubiceos_mixture_pressure_alpha_f32(mixture, forms, forms_len, x, x_len, t, v, out, detail) &
        bind(c, name="rm_cubiceos_mixture_pressure_alpha_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: forms(*)
      integer(c_size_t), value :: forms_len
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: v
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_pressure_alpha_f32
    function c_cubiceos_mixture_z_alpha_f32(mixture, forms, forms_len, x, x_len, t, p, phase, out, detail) &
        bind(c, name="rm_cubiceos_mixture_z_alpha_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: forms(*)
      integer(c_size_t), value :: forms_len
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: p
      integer(c_int32_t), value :: phase
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_z_alpha_f32
    function c_cubiceos_mixture_ln_phi_alpha_f32(mixture, forms, forms_len, x, x_len, t, p, phase, out, &
        out_len, detail) &
        bind(c, name="rm_cubiceos_mixture_ln_phi_alpha_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: forms(*)
      integer(c_size_t), value :: forms_len
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: p
      integer(c_int32_t), value :: phase
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_ln_phi_alpha_f32
    function c_cubiceos_ge_params_f32(method, family, comps, comps_len, ka, kb, kc, k_len, x, x_len, t, ge, &
        ln_gamma, ln_gamma_len, out, detail) &
        bind(c, name="rm_cubiceos_ge_params_f32") result(stat)
      import
      integer(c_int32_t), value :: method
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: ka(*)
      real(c_float), intent(in) :: kb(*)
      real(c_float), intent(in) :: kc(*)
      integer(c_size_t), value :: k_len
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: ge
      real(c_float), intent(in) :: ln_gamma(*)
      integer(c_size_t), value :: ln_gamma_len
      real(c_float), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ge_params_f32
    function c_cubiceos_ge_ln_phi_f32(method, family, comps, comps_len, ka, kb, kc, k_len, x, x_len, t, p, &
        phase, ge, ln_gamma, ln_gamma_len, out, out_len, detail) &
        bind(c, name="rm_cubiceos_ge_ln_phi_f32") result(stat)
      import
      integer(c_int32_t), value :: method
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: ka(*)
      real(c_float), intent(in) :: kb(*)
      real(c_float), intent(in) :: kc(*)
      integer(c_size_t), value :: k_len
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: p
      integer(c_int32_t), value :: phase
      real(c_float), value :: ge
      real(c_float), intent(in) :: ln_gamma(*)
      integer(c_size_t), value :: ln_gamma_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ge_ln_phi_f32
    function c_cubiceos_kij_value_f32(n, ka, kb, kc, k_len, i, j, t, out, detail) &
        bind(c, name="rm_cubiceos_kij_value_f32") result(stat)
      import
      integer(c_size_t), value :: n
      real(c_float), intent(in) :: ka(*)
      real(c_float), intent(in) :: kb(*)
      real(c_float), intent(in) :: kc(*)
      integer(c_size_t), value :: k_len
      integer(c_size_t), value :: i
      integer(c_size_t), value :: j
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_kij_value_f32
    function c_cubiceos_pt_flash_stable_f32(mixture, z, z_len, t, p, x, y, xy_len, out, detail) &
        bind(c, name="rm_cubiceos_pt_flash_stable_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: x(*)
      real(c_float), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      type(rm_cubiceos_flash_f32), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pt_flash_stable_f32
public :: cubiceos_alpha_derivs
  public :: cubiceos_pure_a_derivs
  public :: cubiceos_pressure_alpha
  public :: cubiceos_z_alpha
  public :: cubiceos_ln_phi_alpha
  public :: cubiceos_mixture_pressure_alpha
  public :: cubiceos_mixture_z_alpha
  public :: cubiceos_mixture_ln_phi_alpha
  public :: cubiceos_ge_params
  public :: cubiceos_ge_ln_phi
  public :: cubiceos_kij_value
  public :: cubiceos_pt_flash_stable
  public :: cubiceos_alpha_derivs_f32
  public :: cubiceos_pure_a_derivs_f32
  public :: cubiceos_pressure_alpha_f32
  public :: cubiceos_z_alpha_f32
  public :: cubiceos_ln_phi_alpha_f32
  public :: cubiceos_mixture_pressure_alpha_f32
  public :: cubiceos_mixture_z_alpha_f32
  public :: cubiceos_mixture_ln_phi_alpha_f32
  public :: cubiceos_ge_params_f32
  public :: cubiceos_ge_ln_phi_f32
  public :: cubiceos_kij_value_f32
  public :: cubiceos_pt_flash_stable_f32
  public :: cubiceos_version
  public :: cubiceos_text

  interface
    function c_cubiceos_ln_phi(mixture, x, x_len, t, p, z, out, out_len, detail) &
        bind(c, name="rm_cubiceos_ln_phi") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), value :: z
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi
    function c_cubiceos_ln_phi_f32(mixture, x, x_len, t, p, z, out, out_len, detail) &
        bind(c, name="rm_cubiceos_ln_phi_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), value :: z
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi_f32
    function c_cubiceos_residual_enthalpy(mixture, x, x_len, t, p, z, out, detail) &
        bind(c, name="rm_cubiceos_residual_enthalpy") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), value :: z
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_residual_enthalpy
    function c_cubiceos_residual_enthalpy_f32(mixture, x, x_len, t, p, z, out, detail) &
        bind(c, name="rm_cubiceos_residual_enthalpy_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), value :: z
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_residual_enthalpy_f32
    function c_cubiceos_residual_entropy(mixture, x, x_len, t, p, z, out, detail) &
        bind(c, name="rm_cubiceos_residual_entropy") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), value :: z
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_residual_entropy
    function c_cubiceos_residual_entropy_f32(mixture, x, x_len, t, p, z, out, detail) &
        bind(c, name="rm_cubiceos_residual_entropy_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), value :: z
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_residual_entropy_f32
    function c_cubiceos_residual_gibbs(mixture, x, x_len, t, p, z, out, detail) &
        bind(c, name="rm_cubiceos_residual_gibbs") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), value :: z
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_residual_gibbs
    function c_cubiceos_residual_gibbs_f32(mixture, x, x_len, t, p, z, out, detail) &
        bind(c, name="rm_cubiceos_residual_gibbs_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), value :: z
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_residual_gibbs_f32
    function c_cubiceos_pressure(mixture, x, x_len, t, v, out, detail) &
        bind(c, name="rm_cubiceos_pressure") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), value :: v
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pressure
    function c_cubiceos_pressure_f32(mixture, x, x_len, t, v, out, detail) &
        bind(c, name="rm_cubiceos_pressure_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), value :: v
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pressure_f32
    function c_cubiceos_phase_compositions(z, z_len, k, k_len, v, x, y, xy_len, detail) &
        bind(c, name="rm_cubiceos_phase_compositions") result(stat)
      import
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), intent(in) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_double), value :: v
      real(c_double), intent(inout) :: x(*)
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_phase_compositions
    function c_cubiceos_phase_compositions_f32(z, z_len, k, k_len, v, x, y, xy_len, detail) &
        bind(c, name="rm_cubiceos_phase_compositions_f32") result(stat)
      import
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), intent(in) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_float), value :: v
      real(c_float), intent(inout) :: x(*)
      real(c_float), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_phase_compositions_f32
    function c_cubiceos_tangent_plane_distance(mixture, z, z_len, w, w_len, t, p, out, &
        detail) bind(c, name="rm_cubiceos_tangent_plane_distance") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), intent(in) :: w(*)
      integer(c_size_t), value :: w_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_tangent_plane_distance
    function c_cubiceos_tangent_plane_distance_f32(mixture, z, z_len, w, w_len, t, p, &
        out, detail) bind(c, name="rm_cubiceos_tangent_plane_distance_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), intent(in) :: w(*)
      integer(c_size_t), value :: w_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_tangent_plane_distance_f32
    function c_cubiceos_stability_test(mixture, z, z_len, t, p, out, out_len, tm, detail) &
        bind(c, name="rm_cubiceos_stability_test") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_double), intent(inout) :: tm
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_stability_test
    function c_cubiceos_stability_test_f32(mixture, z, z_len, t, p, out, out_len, tm, &
        detail) bind(c, name="rm_cubiceos_stability_test_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      real(c_float), intent(inout) :: tm
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_stability_test_f32
    function c_cubiceos_pt_flash(mixture, z, z_len, t, p, x, y, xy_len, out, detail) &
        bind(c, name="rm_cubiceos_pt_flash") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: x(*)
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      type(rm_cubiceos_flash), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pt_flash
    function c_cubiceos_pt_flash_f32(mixture, z, z_len, t, p, x, y, xy_len, out, detail) &
        bind(c, name="rm_cubiceos_pt_flash_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: x(*)
      real(c_float), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      type(rm_cubiceos_flash_f32), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pt_flash_f32
    function c_cubiceos_mixture_check(mixture, detail) &
        bind(c, name="rm_cubiceos_mixture_check") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_check
    function c_cubiceos_mixture_check_f32(mixture, detail) &
        bind(c, name="rm_cubiceos_mixture_check_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_check_f32
    function c_cubiceos_mixture_params(mixture, x, x_len, t, work, work_len, out, detail) &
        bind(c, name="rm_cubiceos_mixture_params") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_cubiceos_mix_params), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_params
    function c_cubiceos_mixture_params_f32(mixture, x, x_len, t, work, work_len, out, &
        detail) bind(c, name="rm_cubiceos_mixture_params_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(rm_cubiceos_mix_params_f32), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_params_f32
    function c_cubiceos_reduced(params, t, p, out, detail) &
        bind(c, name="rm_cubiceos_reduced") result(stat)
      import
      type(rm_cubiceos_mix_params), intent(in) :: params
      real(c_double), value :: t
      real(c_double), value :: p
      type(rm_cubiceos_reduced_values), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_reduced
    function c_cubiceos_reduced_f32(params, t, p, out, detail) &
        bind(c, name="rm_cubiceos_reduced_f32") result(stat)
      import
      type(rm_cubiceos_mix_params_f32), intent(in) :: params
      real(c_float), value :: t
      real(c_float), value :: p
      type(rm_cubiceos_reduced_values_f32), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_reduced_f32
    function c_cubiceos_z_roots(family, a, b, out, detail) &
        bind(c, name="rm_cubiceos_z_roots") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: a
      real(c_double), value :: b
      type(rm_cubiceos_roots), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_roots
    function c_cubiceos_z_roots_f32(family, a, b, out, detail) &
        bind(c, name="rm_cubiceos_z_roots_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: a
      real(c_float), value :: b
      type(rm_cubiceos_roots_f32), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_roots_f32
    function c_cubiceos_z_phase(family, a, b, phase, out, detail) &
        bind(c, name="rm_cubiceos_z_phase") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: a
      real(c_double), value :: b
      integer(c_int32_t), value :: phase
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_phase
    function c_cubiceos_z_phase_f32(family, a, b, phase, out, detail) &
        bind(c, name="rm_cubiceos_z_phase_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: a
      real(c_float), value :: b
      integer(c_int32_t), value :: phase
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_phase_f32
    function c_cubiceos_rachford_rice(z, z_len, k, k_len, out, detail) &
        bind(c, name="rm_cubiceos_rachford_rice") result(stat)
      import
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), intent(in) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_rachford_rice
    function c_cubiceos_rachford_rice_f32(z, z_len, k, k_len, out, detail) &
        bind(c, name="rm_cubiceos_rachford_rice_f32") result(stat)
      import
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), intent(in) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_rachford_rice_f32
    function c_cubiceos_omega_a(family, out, detail) &
        bind(c, name="rm_cubiceos_omega_a") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_omega_a
    function c_cubiceos_omega_a_f32(family, out, detail) &
        bind(c, name="rm_cubiceos_omega_a_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_omega_a_f32
    function c_cubiceos_omega_b(family, out, detail) &
        bind(c, name="rm_cubiceos_omega_b") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_omega_b
    function c_cubiceos_omega_b_f32(family, out, detail) &
        bind(c, name="rm_cubiceos_omega_b_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_omega_b_f32
    function c_cubiceos_m_factor(family, omega, out, detail) &
        bind(c, name="rm_cubiceos_m_factor") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: omega
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_m_factor
    function c_cubiceos_m_factor_f32(family, omega, out, detail) &
        bind(c, name="rm_cubiceos_m_factor_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: omega
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_m_factor_f32
    function c_cubiceos_alpha(family, omega, tr, out, detail) &
        bind(c, name="rm_cubiceos_alpha") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), value :: omega
      real(c_double), value :: tr
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_alpha
    function c_cubiceos_alpha_f32(family, omega, tr, out, detail) &
        bind(c, name="rm_cubiceos_alpha_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), value :: omega
      real(c_float), value :: tr
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_alpha_f32
    function c_cubiceos_pure_a(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_pure_a") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_a
    function c_cubiceos_pure_a_f32(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_pure_a_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_a_f32
    function c_cubiceos_pure_da_dt(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_pure_da_dt") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_da_dt
    function c_cubiceos_pure_da_dt_f32(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_pure_da_dt_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_da_dt_f32
    function c_cubiceos_pure_b(family, comp, out, detail) &
        bind(c, name="rm_cubiceos_pure_b") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_b
    function c_cubiceos_pure_b_f32(family, comp, out, detail) &
        bind(c, name="rm_cubiceos_pure_b_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_b_f32
    function c_cubiceos_wilson_k(comp, t, p, out, detail) &
        bind(c, name="rm_cubiceos_wilson_k") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_k
    function c_cubiceos_wilson_k_f32(comp, t, p, out, detail) &
        bind(c, name="rm_cubiceos_wilson_k_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_k_f32
    function c_cubiceos_wilson_ln_k(comp, t, p, out, detail) &
        bind(c, name="rm_cubiceos_wilson_ln_k") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_ln_k
    function c_cubiceos_wilson_ln_k_f32(comp, t, p, out, detail) &
        bind(c, name="rm_cubiceos_wilson_ln_k_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_ln_k_f32
    function c_cubiceos_wilson_pressure(comp, t, out, detail) &
        bind(c, name="rm_cubiceos_wilson_pressure") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_pressure
    function c_cubiceos_wilson_pressure_f32(comp, t, out, detail) &
        bind(c, name="rm_cubiceos_wilson_pressure_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_pressure_f32
    function c_cubiceos_translated_volume(x, x_len, c, c_len, v, out, detail) &
        bind(c, name="rm_cubiceos_translated_volume") result(stat)
      import
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_double), value :: v
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_translated_volume
    function c_cubiceos_translated_volume_f32(x, x_len, c, c_len, v, out, detail) &
        bind(c, name="rm_cubiceos_translated_volume_f32") result(stat)
      import
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(in) :: c(*)
      integer(c_size_t), value :: c_len
      real(c_float), value :: v
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_translated_volume_f32
    function c_cubiceos_ln_phi_shift(c, t, p, out, detail) &
        bind(c, name="rm_cubiceos_ln_phi_shift") result(stat)
      import
      real(c_double), value :: c
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi_shift
    function c_cubiceos_ln_phi_shift_f32(c, t, p, out, detail) &
        bind(c, name="rm_cubiceos_ln_phi_shift_f32") result(stat)
      import
      real(c_float), value :: c
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi_shift_f32
    function c_cubiceos_mixture_d2a_dt2(mixture, x, x_len, t, work, work_len, out, detail) &
        bind(c, name="rm_cubiceos_mixture_d2a_dt2") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_d2a_dt2
    function c_cubiceos_mixture_d2a_dt2_f32(mixture, x, x_len, t, work, work_len, out, &
        detail) bind(c, name="rm_cubiceos_mixture_d2a_dt2_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_mixture_d2a_dt2_f32
    function c_cubiceos_wilson_bubble_pressure(comps, comps_len, x, x_len, t, out, detail) &
        bind(c, name="rm_cubiceos_wilson_bubble_pressure") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_bubble_pressure
    function c_cubiceos_wilson_bubble_pressure_f32(comps, comps_len, x, x_len, t, out, &
        detail) bind(c, name="rm_cubiceos_wilson_bubble_pressure_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_bubble_pressure_f32
    function c_cubiceos_wilson_dew_pressure(comps, comps_len, y, y_len, t, out, detail) &
        bind(c, name="rm_cubiceos_wilson_dew_pressure") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_dew_pressure
    function c_cubiceos_wilson_dew_pressure_f32(comps, comps_len, y, y_len, t, out, detail) &
        bind(c, name="rm_cubiceos_wilson_dew_pressure_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_dew_pressure_f32
    function c_cubiceos_wilson_bubble_temperature(comps, comps_len, x, x_len, p, out, &
        detail) bind(c, name="rm_cubiceos_wilson_bubble_temperature") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_bubble_temperature
    function c_cubiceos_wilson_bubble_temperature_f32(comps, comps_len, x, x_len, p, out, &
        detail) bind(c, name="rm_cubiceos_wilson_bubble_temperature_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_bubble_temperature_f32
    function c_cubiceos_wilson_dew_temperature(comps, comps_len, y, y_len, p, out, detail) &
        bind(c, name="rm_cubiceos_wilson_dew_temperature") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_dew_temperature
    function c_cubiceos_wilson_dew_temperature_f32(comps, comps_len, y, y_len, p, out, &
        detail) bind(c, name="rm_cubiceos_wilson_dew_temperature_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_dew_temperature_f32
    function c_cubiceos_wilson_vapor_fraction(comps, comps_len, z, z_len, t, p, k, k_len, &
        out, detail) bind(c, name="rm_cubiceos_wilson_vapor_fraction") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_vapor_fraction
    function c_cubiceos_wilson_vapor_fraction_f32(comps, comps_len, z, z_len, t, p, k, &
        k_len, out, detail) bind(c, name="rm_cubiceos_wilson_vapor_fraction_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: k(*)
      integer(c_size_t), value :: k_len
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_vapor_fraction_f32
    function c_cubiceos_wilson_flash(comps, comps_len, z, z_len, t, p, k, x, y, xyk_len, &
        out, detail) bind(c, name="rm_cubiceos_wilson_flash") result(stat)
      import
      type(rm_cubiceos_component), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t
      real(c_double), value :: p
      real(c_double), intent(inout) :: k(*)
      real(c_double), intent(inout) :: x(*)
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: xyk_len
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_flash
    function c_cubiceos_wilson_flash_f32(comps, comps_len, z, z_len, t, p, k, x, y, &
        xyk_len, out, detail) bind(c, name="rm_cubiceos_wilson_flash_f32") result(stat)
      import
      type(rm_cubiceos_component_f32), intent(in) :: comps(*)
      integer(c_size_t), value :: comps_len
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t
      real(c_float), value :: p
      real(c_float), intent(inout) :: k(*)
      real(c_float), intent(inout) :: x(*)
      real(c_float), intent(inout) :: y(*)
      integer(c_size_t), value :: xyk_len
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_flash_f32
    function c_cubiceos_saturation_pressure(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_saturation_pressure") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_pressure
    function c_cubiceos_saturation_pressure_f32(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_saturation_pressure_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_pressure_f32
    function c_cubiceos_saturation_z(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_saturation_z") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: t
      real(c_double), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_z
    function c_cubiceos_saturation_z_f32(family, comp, t, out, detail) &
        bind(c, name="rm_cubiceos_saturation_z_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: t
      real(c_float), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_z_f32
    function c_cubiceos_saturation_temperature(family, comp, p, out, detail) &
        bind(c, name="rm_cubiceos_saturation_temperature") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component), intent(in) :: comp
      real(c_double), value :: p
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_temperature
    function c_cubiceos_saturation_temperature_f32(family, comp, p, out, detail) &
        bind(c, name="rm_cubiceos_saturation_temperature_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      type(rm_cubiceos_component_f32), intent(in) :: comp
      real(c_float), value :: p
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_temperature_f32
    function c_cubiceos_bubble_pressure(mixture, x, x_len, t, y, y_len, out, detail) &
        bind(c, name="rm_cubiceos_bubble_pressure") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_bubble_pressure
    function c_cubiceos_bubble_pressure_f32(mixture, x, x_len, t, y, y_len, out, detail) &
        bind(c, name="rm_cubiceos_bubble_pressure_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_bubble_pressure_f32
    function c_cubiceos_dew_pressure(mixture, y, y_len, t, x, x_len, out, detail) &
        bind(c, name="rm_cubiceos_dew_pressure") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_double), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_dew_pressure
    function c_cubiceos_dew_pressure_f32(mixture, y, y_len, t, x, x_len, out, detail) &
        bind(c, name="rm_cubiceos_dew_pressure_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: y(*)
      integer(c_size_t), value :: y_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: x(*)
      integer(c_size_t), value :: x_len
      real(c_float), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_dew_pressure_f32

    function c_error_kind(code) bind(c, name="rm_cubiceos_error_kind") result(kind)
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function c_error_kind
    function c_error_kind_name(code) bind(c, name="rm_cubiceos_error_kind_name") result(text)
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: text
    end function c_error_kind_name
    function c_version() bind(c, name="rm_cubiceos_version") result(text)
      import
      type(c_ptr) :: text
    end function c_version
    function c_strlen(text) bind(c, name="strlen") result(length)
      import
      type(c_ptr), value :: text
      integer(c_size_t) :: length
    end function c_strlen
  end interface

contains

  !> A mixture that points to the caller's arrays. Keep them alive and unchanged.
  function cubiceos_mixture_of(comps, family, kij) result(mixture)
    type(rm_cubiceos_component), intent(in), contiguous, target :: comps(:)
    integer(c_int32_t), intent(in) :: family
    real(c_double), intent(in), contiguous, target, optional :: kij(:)
    type(rm_cubiceos_mixture) :: mixture
    type(rm_cubiceos_component), save, target :: nothing(1)

    if (size(comps) > 0) then
      mixture%comps = c_loc(comps)
    else
      mixture%comps = c_loc(nothing)
    end if
    mixture%comps_len = int(size(comps), c_size_t)
    mixture%kij = c_null_ptr
    mixture%kij_len = 0_c_size_t
    if (present(kij)) then
      if (size(kij) > 0) then
        mixture%kij = c_loc(kij)
        mixture%kij_len = int(size(kij), c_size_t)
      end if
    end if
    mixture%family = family
  end function cubiceos_mixture_of

  !> A mixture that points to the caller's arrays. Keep them alive and unchanged.
  function cubiceos_mixture_of_f32(comps, family, kij) result(mixture)
    type(rm_cubiceos_component_f32), intent(in), contiguous, target :: comps(:)
    integer(c_int32_t), intent(in) :: family
    real(c_float), intent(in), contiguous, target, optional :: kij(:)
    type(rm_cubiceos_mixture_f32) :: mixture
    type(rm_cubiceos_component_f32), save, target :: nothing_f32(1)

    if (size(comps) > 0) then
      mixture%comps = c_loc(comps)
    else
      mixture%comps = c_loc(nothing_f32)
    end if
    mixture%comps_len = int(size(comps), c_size_t)
    mixture%kij = c_null_ptr
    mixture%kij_len = 0_c_size_t
    if (present(kij)) then
      if (size(kij) > 0) then
        mixture%kij = c_loc(kij)
        mixture%kij_len = int(size(kij), c_size_t)
      end if
    end if
    mixture%family = family
  end function cubiceos_mixture_of_f32

  !> The kind of a status: one of CUBICEOS_OK, CUBICEOS_INVALID_INPUT and so on.
  function cubiceos_error_kind(code) result(kind)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: kind

    kind = c_error_kind(code)
  end function cubiceos_error_kind

  function cubiceos_error_kind_name(code) result(text)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: text

    text = from_c(c_error_kind_name(code))
  end function cubiceos_error_kind_name

  function cubiceos_version() result(text)
    character(len=:), allocatable :: text

    text = from_c(c_version())
  end function cubiceos_version

  !> The text of the field or reason of an error detail, up to its first null character.
  function cubiceos_text(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: i

    text = ""
    do i = 1, size(chars)
      if (chars(i) == c_null_char) exit
      text = text // chars(i)
    end do
  end function cubiceos_text

  function from_c(pointer) result(text)
    type(c_ptr), intent(in) :: pointer
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)

    call c_f_pointer(pointer, chars, [c_strlen(pointer)])
    text = cubiceos_text(chars)
  end function from_c

  function cubiceos_ln_phi(mixture, x, t, p, z, out, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: z
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(inout), contiguous :: out(:)
    integer(c_int32_t) :: stat
    stat = c_cubiceos_ln_phi(mixture, x, int(size(x), c_size_t), t, p, z, out, &
        int(size(out), c_size_t), detail)
  end function cubiceos_ln_phi

  function cubiceos_ln_phi_f32(mixture, x, t, p, z, out, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: z
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(inout), contiguous :: out(:)
    integer(c_int32_t) :: stat
    stat = c_cubiceos_ln_phi_f32(mixture, x, int(size(x), c_size_t), t, p, z, out, &
        int(size(out), c_size_t), detail)
  end function cubiceos_ln_phi_f32

  function cubiceos_residual_enthalpy(mixture, x, t, p, z, out, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: z
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_residual_enthalpy(mixture, x, int(size(x), c_size_t), t, p, z, out, &
        detail)
  end function cubiceos_residual_enthalpy

  function cubiceos_residual_enthalpy_f32(mixture, x, t, p, z, out, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: z
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_residual_enthalpy_f32(mixture, x, int(size(x), c_size_t), t, p, z, &
        out, detail)
  end function cubiceos_residual_enthalpy_f32

  function cubiceos_residual_entropy(mixture, x, t, p, z, out, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: z
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_residual_entropy(mixture, x, int(size(x), c_size_t), t, p, z, out, &
        detail)
  end function cubiceos_residual_entropy

  function cubiceos_residual_entropy_f32(mixture, x, t, p, z, out, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: z
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_residual_entropy_f32(mixture, x, int(size(x), c_size_t), t, p, z, &
        out, detail)
  end function cubiceos_residual_entropy_f32

  function cubiceos_residual_gibbs(mixture, x, t, p, z, out, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: z
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_residual_gibbs(mixture, x, int(size(x), c_size_t), t, p, z, out, &
        detail)
  end function cubiceos_residual_gibbs

  function cubiceos_residual_gibbs_f32(mixture, x, t, p, z, out, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: z
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_residual_gibbs_f32(mixture, x, int(size(x), c_size_t), t, p, z, &
        out, detail)
  end function cubiceos_residual_gibbs_f32

  function cubiceos_pressure(mixture, x, t, v, out, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: v
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pressure(mixture, x, int(size(x), c_size_t), t, v, out, detail)
  end function cubiceos_pressure

  function cubiceos_pressure_f32(mixture, x, t, v, out, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: v
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pressure_f32(mixture, x, int(size(x), c_size_t), t, v, out, detail)
  end function cubiceos_pressure_f32

  function cubiceos_phase_compositions(z, k, v, x, y, detail) result(stat)
    real(c_double), intent(in) :: v
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(in), contiguous :: k(:)
    real(c_double), intent(inout), contiguous :: x(:)
    real(c_double), intent(inout), contiguous :: y(:)
    integer(c_int32_t) :: stat
    stat = c_cubiceos_phase_compositions(z, int(size(z), c_size_t), k, &
        int(size(k), c_size_t), v, x, y, int(min(size(x), size(y)), c_size_t), detail)
  end function cubiceos_phase_compositions

  function cubiceos_phase_compositions_f32(z, k, v, x, y, detail) result(stat)
    real(c_float), intent(in) :: v
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(in), contiguous :: k(:)
    real(c_float), intent(inout), contiguous :: x(:)
    real(c_float), intent(inout), contiguous :: y(:)
    integer(c_int32_t) :: stat
    stat = c_cubiceos_phase_compositions_f32(z, int(size(z), c_size_t), k, &
        int(size(k), c_size_t), v, x, y, int(min(size(x), size(y)), c_size_t), detail)
  end function cubiceos_phase_compositions_f32

  function cubiceos_tangent_plane_distance(mixture, z, w, t, p, out, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(in), contiguous :: w(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_tangent_plane_distance(mixture, z, int(size(z), c_size_t), w, &
        int(size(w), c_size_t), t, p, out, detail)
  end function cubiceos_tangent_plane_distance

  function cubiceos_tangent_plane_distance_f32(mixture, z, w, t, p, out, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(in), contiguous :: w(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_tangent_plane_distance_f32(mixture, z, int(size(z), c_size_t), w, &
        int(size(w), c_size_t), t, p, out, detail)
  end function cubiceos_tangent_plane_distance_f32

  function cubiceos_stability_test(mixture, z, t, p, out, tm, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(inout), contiguous :: out(:)
    real(c_double), intent(inout) :: tm
    integer(c_int32_t) :: stat
    stat = c_cubiceos_stability_test(mixture, z, int(size(z), c_size_t), t, p, out, &
        int(size(out), c_size_t), tm, detail)
  end function cubiceos_stability_test

  function cubiceos_stability_test_f32(mixture, z, t, p, out, tm, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(inout), contiguous :: out(:)
    real(c_float), intent(inout) :: tm
    integer(c_int32_t) :: stat
    stat = c_cubiceos_stability_test_f32(mixture, z, int(size(z), c_size_t), t, p, out, &
        int(size(out), c_size_t), tm, detail)
  end function cubiceos_stability_test_f32

  function cubiceos_pt_flash(mixture, z, t, p, x, y, out, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(inout), contiguous :: x(:)
    real(c_double), intent(inout), contiguous :: y(:)
    type(rm_cubiceos_flash), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pt_flash(mixture, z, int(size(z), c_size_t), t, p, x, y, &
        int(min(size(x), size(y)), c_size_t), out, detail)
  end function cubiceos_pt_flash

  function cubiceos_pt_flash_f32(mixture, z, t, p, x, y, out, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(inout), contiguous :: x(:)
    real(c_float), intent(inout), contiguous :: y(:)
    type(rm_cubiceos_flash_f32), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pt_flash_f32(mixture, z, int(size(z), c_size_t), t, p, x, y, &
        int(min(size(x), size(y)), c_size_t), out, detail)
  end function cubiceos_pt_flash_f32

  function cubiceos_mixture_check(mixture, detail) result(stat)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    integer(c_int32_t) :: stat
    stat = c_cubiceos_mixture_check(mixture, detail)
  end function cubiceos_mixture_check

  function cubiceos_mixture_check_f32(mixture, detail) result(stat)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    integer(c_int32_t) :: stat
    stat = c_cubiceos_mixture_check_f32(mixture, detail)
  end function cubiceos_mixture_check_f32

  function cubiceos_mixture_params(mixture, x, t, work, out, detail) result(stat)
    real(c_double), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(inout), contiguous :: work(:)
    type(rm_cubiceos_mix_params), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_mixture_params(mixture, x, int(size(x), c_size_t), t, work, &
        int(size(work), c_size_t), out, detail)
  end function cubiceos_mixture_params

  function cubiceos_mixture_params_f32(mixture, x, t, work, out, detail) result(stat)
    real(c_float), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(inout), contiguous :: work(:)
    type(rm_cubiceos_mix_params_f32), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_mixture_params_f32(mixture, x, int(size(x), c_size_t), t, work, &
        int(size(work), c_size_t), out, detail)
  end function cubiceos_mixture_params_f32

  function cubiceos_reduced(params, t, p, out, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mix_params), intent(in) :: params
    type(rm_cubiceos_reduced_values), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_reduced(params, t, p, out, detail)
  end function cubiceos_reduced

  function cubiceos_reduced_f32(params, t, p, out, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mix_params_f32), intent(in) :: params
    type(rm_cubiceos_reduced_values_f32), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_reduced_f32(params, t, p, out, detail)
  end function cubiceos_reduced_f32

  function cubiceos_z_roots(family, a, b, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_roots), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_z_roots(family, a, b, out, detail)
  end function cubiceos_z_roots

  function cubiceos_z_roots_f32(family, a, b, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_roots_f32), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_z_roots_f32(family, a, b, out, detail)
  end function cubiceos_z_roots_f32

  function cubiceos_z_phase(family, a, b, phase, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    integer(c_int32_t), intent(in) :: phase
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_z_phase(family, a, b, phase, out, detail)
  end function cubiceos_z_phase

  function cubiceos_z_phase_f32(family, a, b, phase, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    integer(c_int32_t), intent(in) :: phase
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_z_phase_f32(family, a, b, phase, out, detail)
  end function cubiceos_z_phase_f32

  function cubiceos_rachford_rice(z, k, out, detail) result(stat)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(in), contiguous :: k(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_rachford_rice(z, int(size(z), c_size_t), k, int(size(k), c_size_t), &
        out, detail)
  end function cubiceos_rachford_rice

  function cubiceos_rachford_rice_f32(z, k, out, detail) result(stat)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(in), contiguous :: k(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_rachford_rice_f32(z, int(size(z), c_size_t), k, &
        int(size(k), c_size_t), out, detail)
  end function cubiceos_rachford_rice_f32

  function cubiceos_omega_a(family, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_omega_a(family, out, detail)
  end function cubiceos_omega_a

  function cubiceos_omega_a_f32(family, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_omega_a_f32(family, out, detail)
  end function cubiceos_omega_a_f32

  function cubiceos_omega_b(family, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_omega_b(family, out, detail)
  end function cubiceos_omega_b

  function cubiceos_omega_b_f32(family, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_omega_b_f32(family, out, detail)
  end function cubiceos_omega_b_f32

  function cubiceos_m_factor(family, omega, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_double), intent(in) :: omega
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_m_factor(family, omega, out, detail)
  end function cubiceos_m_factor

  function cubiceos_m_factor_f32(family, omega, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_float), intent(in) :: omega
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_m_factor_f32(family, omega, out, detail)
  end function cubiceos_m_factor_f32

  function cubiceos_alpha(family, omega, tr, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_double), intent(in) :: omega
    real(c_double), intent(in) :: tr
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_alpha(family, omega, tr, out, detail)
  end function cubiceos_alpha

  function cubiceos_alpha_f32(family, omega, tr, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_float), intent(in) :: omega
    real(c_float), intent(in) :: tr
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_alpha_f32(family, omega, tr, out, detail)
  end function cubiceos_alpha_f32

  function cubiceos_pure_a(family, comp, t, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_double), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pure_a(family, comp, t, out, detail)
  end function cubiceos_pure_a

  function cubiceos_pure_a_f32(family, comp, t, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_float), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pure_a_f32(family, comp, t, out, detail)
  end function cubiceos_pure_a_f32

  function cubiceos_pure_da_dt(family, comp, t, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_double), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pure_da_dt(family, comp, t, out, detail)
  end function cubiceos_pure_da_dt

  function cubiceos_pure_da_dt_f32(family, comp, t, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_float), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pure_da_dt_f32(family, comp, t, out, detail)
  end function cubiceos_pure_da_dt_f32

  function cubiceos_pure_b(family, comp, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pure_b(family, comp, out, detail)
  end function cubiceos_pure_b

  function cubiceos_pure_b_f32(family, comp, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pure_b_f32(family, comp, out, detail)
  end function cubiceos_pure_b_f32

  function cubiceos_wilson_k(comp, t, p, out, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_k(comp, t, p, out, detail)
  end function cubiceos_wilson_k

  function cubiceos_wilson_k_f32(comp, t, p, out, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_k_f32(comp, t, p, out, detail)
  end function cubiceos_wilson_k_f32

  function cubiceos_wilson_ln_k(comp, t, p, out, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_ln_k(comp, t, p, out, detail)
  end function cubiceos_wilson_ln_k

  function cubiceos_wilson_ln_k_f32(comp, t, p, out, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_ln_k_f32(comp, t, p, out, detail)
  end function cubiceos_wilson_ln_k_f32

  function cubiceos_wilson_pressure(comp, t, out, detail) result(stat)
    real(c_double), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_pressure(comp, t, out, detail)
  end function cubiceos_wilson_pressure

  function cubiceos_wilson_pressure_f32(comp, t, out, detail) result(stat)
    real(c_float), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_pressure_f32(comp, t, out, detail)
  end function cubiceos_wilson_pressure_f32

  function cubiceos_translated_volume(x, c, v, out, detail) result(stat)
    real(c_double), intent(in) :: v
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(in), contiguous :: c(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_translated_volume(x, int(size(x), c_size_t), c, &
        int(size(c), c_size_t), v, out, detail)
  end function cubiceos_translated_volume

  function cubiceos_translated_volume_f32(x, c, v, out, detail) result(stat)
    real(c_float), intent(in) :: v
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(in), contiguous :: c(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_translated_volume_f32(x, int(size(x), c_size_t), c, &
        int(size(c), c_size_t), v, out, detail)
  end function cubiceos_translated_volume_f32

  function cubiceos_ln_phi_shift(c, t, p, out, detail) result(stat)
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_ln_phi_shift(c, t, p, out, detail)
  end function cubiceos_ln_phi_shift

  function cubiceos_ln_phi_shift_f32(c, t, p, out, detail) result(stat)
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_ln_phi_shift_f32(c, t, p, out, detail)
  end function cubiceos_ln_phi_shift_f32

  function cubiceos_mixture_d2a_dt2(mixture, x, t, work, out, detail) result(stat)
    real(c_double), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(inout), contiguous :: work(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_mixture_d2a_dt2(mixture, x, int(size(x), c_size_t), t, work, &
        int(size(work), c_size_t), out, detail)
  end function cubiceos_mixture_d2a_dt2

  function cubiceos_mixture_d2a_dt2_f32(mixture, x, t, work, out, detail) result(stat)
    real(c_float), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(inout), contiguous :: work(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_mixture_d2a_dt2_f32(mixture, x, int(size(x), c_size_t), t, work, &
        int(size(work), c_size_t), out, detail)
  end function cubiceos_mixture_d2a_dt2_f32

  function cubiceos_wilson_bubble_pressure(comps, x, t, out, detail) result(stat)
    real(c_double), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in), contiguous :: comps(:)
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_bubble_pressure(comps, int(size(comps), c_size_t), x, &
        int(size(x), c_size_t), t, out, detail)
  end function cubiceos_wilson_bubble_pressure

  function cubiceos_wilson_bubble_pressure_f32(comps, x, t, out, detail) result(stat)
    real(c_float), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in), contiguous :: comps(:)
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_bubble_pressure_f32(comps, int(size(comps), c_size_t), x, &
        int(size(x), c_size_t), t, out, detail)
  end function cubiceos_wilson_bubble_pressure_f32

  function cubiceos_wilson_dew_pressure(comps, y, t, out, detail) result(stat)
    real(c_double), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in), contiguous :: comps(:)
    real(c_double), intent(in), contiguous :: y(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_dew_pressure(comps, int(size(comps), c_size_t), y, &
        int(size(y), c_size_t), t, out, detail)
  end function cubiceos_wilson_dew_pressure

  function cubiceos_wilson_dew_pressure_f32(comps, y, t, out, detail) result(stat)
    real(c_float), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in), contiguous :: comps(:)
    real(c_float), intent(in), contiguous :: y(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_dew_pressure_f32(comps, int(size(comps), c_size_t), y, &
        int(size(y), c_size_t), t, out, detail)
  end function cubiceos_wilson_dew_pressure_f32

  function cubiceos_wilson_bubble_temperature(comps, x, p, out, detail) result(stat)
    real(c_double), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in), contiguous :: comps(:)
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_bubble_temperature(comps, int(size(comps), c_size_t), x, &
        int(size(x), c_size_t), p, out, detail)
  end function cubiceos_wilson_bubble_temperature

  function cubiceos_wilson_bubble_temperature_f32(comps, x, p, out, detail) result(stat)
    real(c_float), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in), contiguous :: comps(:)
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_bubble_temperature_f32(comps, int(size(comps), c_size_t), x, &
        int(size(x), c_size_t), p, out, detail)
  end function cubiceos_wilson_bubble_temperature_f32

  function cubiceos_wilson_dew_temperature(comps, y, p, out, detail) result(stat)
    real(c_double), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in), contiguous :: comps(:)
    real(c_double), intent(in), contiguous :: y(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_dew_temperature(comps, int(size(comps), c_size_t), y, &
        int(size(y), c_size_t), p, out, detail)
  end function cubiceos_wilson_dew_temperature

  function cubiceos_wilson_dew_temperature_f32(comps, y, p, out, detail) result(stat)
    real(c_float), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in), contiguous :: comps(:)
    real(c_float), intent(in), contiguous :: y(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_dew_temperature_f32(comps, int(size(comps), c_size_t), y, &
        int(size(y), c_size_t), p, out, detail)
  end function cubiceos_wilson_dew_temperature_f32

  function cubiceos_wilson_vapor_fraction(comps, z, t, p, k, out, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in), contiguous :: comps(:)
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(inout), contiguous :: k(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_vapor_fraction(comps, int(size(comps), c_size_t), z, &
        int(size(z), c_size_t), t, p, k, int(size(k), c_size_t), out, detail)
  end function cubiceos_wilson_vapor_fraction

  function cubiceos_wilson_vapor_fraction_f32(comps, z, t, p, k, out, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in), contiguous :: comps(:)
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(inout), contiguous :: k(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_vapor_fraction_f32(comps, int(size(comps), c_size_t), z, &
        int(size(z), c_size_t), t, p, k, int(size(k), c_size_t), out, detail)
  end function cubiceos_wilson_vapor_fraction_f32

  function cubiceos_wilson_flash(comps, z, t, p, k, x, y, out, detail) result(stat)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in), contiguous :: comps(:)
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(inout), contiguous :: k(:)
    real(c_double), intent(inout), contiguous :: x(:)
    real(c_double), intent(inout), contiguous :: y(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_flash(comps, int(size(comps), c_size_t), z, &
        int(size(z), c_size_t), t, p, k, x, y, &
        int(min(size(k), size(x), size(y)), c_size_t), out, detail)
  end function cubiceos_wilson_flash

  function cubiceos_wilson_flash_f32(comps, z, t, p, k, x, y, out, detail) result(stat)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in), contiguous :: comps(:)
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(inout), contiguous :: k(:)
    real(c_float), intent(inout), contiguous :: x(:)
    real(c_float), intent(inout), contiguous :: y(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_wilson_flash_f32(comps, int(size(comps), c_size_t), z, &
        int(size(z), c_size_t), t, p, k, x, y, &
        int(min(size(k), size(x), size(y)), c_size_t), out, detail)
  end function cubiceos_wilson_flash_f32

  function cubiceos_saturation_pressure(family, comp, t, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_double), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_saturation_pressure(family, comp, t, out, detail)
  end function cubiceos_saturation_pressure

  function cubiceos_saturation_pressure_f32(family, comp, t, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_float), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_saturation_pressure_f32(family, comp, t, out, detail)
  end function cubiceos_saturation_pressure_f32

  function cubiceos_saturation_z(family, comp, t, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_double), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(inout) :: out(2)
    integer(c_int32_t) :: stat
    stat = c_cubiceos_saturation_z(family, comp, t, out, detail)
  end function cubiceos_saturation_z

  function cubiceos_saturation_z_f32(family, comp, t, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_float), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(inout) :: out(2)
    integer(c_int32_t) :: stat
    stat = c_cubiceos_saturation_z_f32(family, comp, t, out, detail)
  end function cubiceos_saturation_z_f32

  function cubiceos_saturation_temperature(family, comp, p, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_double), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_saturation_temperature(family, comp, p, out, detail)
  end function cubiceos_saturation_temperature

  function cubiceos_saturation_temperature_f32(family, comp, p, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    real(c_float), intent(in) :: p
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_saturation_temperature_f32(family, comp, p, out, detail)
  end function cubiceos_saturation_temperature_f32

  function cubiceos_bubble_pressure(mixture, x, t, y, out, detail) result(stat)
    real(c_double), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(inout), contiguous :: y(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_bubble_pressure(mixture, x, int(size(x), c_size_t), t, y, &
        int(size(y), c_size_t), out, detail)
  end function cubiceos_bubble_pressure

  function cubiceos_bubble_pressure_f32(mixture, x, t, y, out, detail) result(stat)
    real(c_float), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(inout), contiguous :: y(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_bubble_pressure_f32(mixture, x, int(size(x), c_size_t), t, y, &
        int(size(y), c_size_t), out, detail)
  end function cubiceos_bubble_pressure_f32

  function cubiceos_dew_pressure(mixture, y, t, x, out, detail) result(stat)
    real(c_double), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: y(:)
    real(c_double), intent(inout), contiguous :: x(:)
    real(c_double), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_dew_pressure(mixture, y, int(size(y), c_size_t), t, x, &
        int(size(x), c_size_t), out, detail)
  end function cubiceos_dew_pressure

  function cubiceos_dew_pressure_f32(mixture, y, t, x, out, detail) result(stat)
    real(c_float), intent(in) :: t
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: y(:)
    real(c_float), intent(inout), contiguous :: x(:)
    real(c_float), intent(inout) :: out
    integer(c_int32_t) :: stat
    stat = c_cubiceos_dew_pressure_f32(mixture, y, int(size(y), c_size_t), t, x, &
        int(size(x), c_size_t), out, detail)
  end function cubiceos_dew_pressure_f32
  function cubiceos_alpha_derivs(form, f1, f2, f3, tc, t, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: form
    real(c_double), intent(in) :: f1
    real(c_double), intent(in) :: f2
    real(c_double), intent(in) :: f3
    real(c_double), intent(in) :: tc
    real(c_double), intent(in) :: t
    real(c_double), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 3) then
      return
    end if
    stat = c_cubiceos_alpha_derivs(form, f1, f2, f3, tc, t, out, &
        detail)
  end function cubiceos_alpha_derivs

  function cubiceos_pure_a_derivs(family, form, f1, f2, f3, comp, t, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    integer(c_int32_t), intent(in) :: form
    real(c_double), intent(in) :: f1
    real(c_double), intent(in) :: f2
    real(c_double), intent(in) :: f3
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(in) :: t
    real(c_double), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 3) then
      return
    end if
    stat = c_cubiceos_pure_a_derivs(family, form, f1, f2, f3, comp, t, out, &
        detail)
  end function cubiceos_pure_a_derivs

  function cubiceos_pressure_alpha(family, form, f1, f2, f3, comp, t, v, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    integer(c_int32_t), intent(in) :: form
    real(c_double), intent(in) :: f1
    real(c_double), intent(in) :: f2
    real(c_double), intent(in) :: f3
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: v
    real(c_double), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pressure_alpha(family, form, f1, f2, f3, comp, t, v, out, &
        detail)
  end function cubiceos_pressure_alpha

  function cubiceos_z_alpha(family, form, f1, f2, f3, comp, t, p, phase, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    integer(c_int32_t), intent(in) :: form
    real(c_double), intent(in) :: f1
    real(c_double), intent(in) :: f2
    real(c_double), intent(in) :: f3
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    integer(c_int32_t), intent(in) :: phase
    real(c_double), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_z_alpha(family, form, f1, f2, f3, comp, t, p, phase, out, &
        detail)
  end function cubiceos_z_alpha

  function cubiceos_ln_phi_alpha(family, form, f1, f2, f3, comp, t, p, phase, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    integer(c_int32_t), intent(in) :: form
    real(c_double), intent(in) :: f1
    real(c_double), intent(in) :: f2
    real(c_double), intent(in) :: f3
    type(rm_cubiceos_component), intent(in) :: comp
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    integer(c_int32_t), intent(in) :: phase
    real(c_double), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_ln_phi_alpha(family, form, f1, f2, f3, comp, t, p, phase, out, &
        detail)
  end function cubiceos_ln_phi_alpha

  function cubiceos_mixture_pressure_alpha(mixture, forms, x, t, v, out, detail) result(stat)
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: forms(:)
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: v
    real(c_double), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_mixture_pressure_alpha(mixture, forms, int(size(forms), c_size_t), x, int(size(x), c_size_t), t, v, out, &
        detail)
  end function cubiceos_mixture_pressure_alpha

  function cubiceos_mixture_z_alpha(mixture, forms, x, t, p, phase, out, detail) result(stat)
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: forms(:)
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    integer(c_int32_t), intent(in) :: phase
    real(c_double), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_mixture_z_alpha(mixture, forms, int(size(forms), c_size_t), x, int(size(x), c_size_t), t, p, phase, out, &
        detail)
  end function cubiceos_mixture_z_alpha

  function cubiceos_mixture_ln_phi_alpha(mixture, forms, x, t, p, phase, out, detail) result(stat)
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: forms(:)
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    integer(c_int32_t), intent(in) :: phase
    real(c_double), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_mixture_ln_phi_alpha(mixture, forms, int(size(forms), c_size_t), x, int(size(x), c_size_t), t, p, phase, out, int(size(out), c_size_t), &
        detail)
  end function cubiceos_mixture_ln_phi_alpha

  function cubiceos_ge_params(method, family, comps, ka, kb, kc, x, t, ge, ln_gamma, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: method
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component), intent(in), contiguous :: comps(:)
    real(c_double), intent(in), contiguous :: ka(:)
    real(c_double), intent(in), contiguous :: kb(:)
    real(c_double), intent(in), contiguous :: kc(:)
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: ge
    real(c_double), intent(in), contiguous :: ln_gamma(:)
    real(c_double), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 2) then
      return
    end if
    stat = c_cubiceos_ge_params(method, family, comps, int(size(comps), c_size_t), ka, kb, kc, int(size(ka), c_size_t), x, int(size(x), c_size_t), t, ge, ln_gamma, int(size(ln_gamma), c_size_t), out, &
        detail)
  end function cubiceos_ge_params

  function cubiceos_ge_ln_phi(method, family, comps, ka, kb, kc, x, t, p, phase, ge, ln_gamma, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: method
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component), intent(in), contiguous :: comps(:)
    real(c_double), intent(in), contiguous :: ka(:)
    real(c_double), intent(in), contiguous :: kb(:)
    real(c_double), intent(in), contiguous :: kc(:)
    real(c_double), intent(in), contiguous :: x(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    integer(c_int32_t), intent(in) :: phase
    real(c_double), intent(in) :: ge
    real(c_double), intent(in), contiguous :: ln_gamma(:)
    real(c_double), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_ge_ln_phi(method, family, comps, int(size(comps), c_size_t), ka, kb, kc, int(size(ka), c_size_t), x, int(size(x), c_size_t), t, p, phase, ge, ln_gamma, int(size(ln_gamma), c_size_t), out, int(size(out), c_size_t), &
        detail)
  end function cubiceos_ge_ln_phi

  function cubiceos_kij_value(n, ka, kb, kc, i, j, t, out, detail) result(stat)
    integer(c_size_t), intent(in) :: n
    real(c_double), intent(in), contiguous :: ka(:)
    real(c_double), intent(in), contiguous :: kb(:)
    real(c_double), intent(in), contiguous :: kc(:)
    integer(c_size_t), intent(in) :: i
    integer(c_size_t), intent(in) :: j
    real(c_double), intent(in) :: t
    real(c_double), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_kij_value(n, ka, kb, kc, int(size(ka), c_size_t), i, j, t, out, &
        detail)
  end function cubiceos_kij_value

  function cubiceos_pt_flash_stable(mixture, z, t, p, x, y, out, detail) result(stat)
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: p
    real(c_double), intent(inout), contiguous :: x(:)
    real(c_double), intent(inout), contiguous :: y(:)
    type(rm_cubiceos_flash), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pt_flash_stable(mixture, z, int(size(z), c_size_t), t, p, x, y, int(min(size(x), size(y)), c_size_t), out, &
        detail)
  end function cubiceos_pt_flash_stable

  function cubiceos_alpha_derivs_f32(form, f1, f2, f3, tc, t, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: form
    real(c_float), intent(in) :: f1
    real(c_float), intent(in) :: f2
    real(c_float), intent(in) :: f3
    real(c_float), intent(in) :: tc
    real(c_float), intent(in) :: t
    real(c_float), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 3) then
      return
    end if
    stat = c_cubiceos_alpha_derivs_f32(form, f1, f2, f3, tc, t, out, &
        detail)
  end function cubiceos_alpha_derivs_f32

  function cubiceos_pure_a_derivs_f32(family, form, f1, f2, f3, comp, t, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    integer(c_int32_t), intent(in) :: form
    real(c_float), intent(in) :: f1
    real(c_float), intent(in) :: f2
    real(c_float), intent(in) :: f3
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(in) :: t
    real(c_float), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 3) then
      return
    end if
    stat = c_cubiceos_pure_a_derivs_f32(family, form, f1, f2, f3, comp, t, out, &
        detail)
  end function cubiceos_pure_a_derivs_f32

  function cubiceos_pressure_alpha_f32(family, form, f1, f2, f3, comp, t, v, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    integer(c_int32_t), intent(in) :: form
    real(c_float), intent(in) :: f1
    real(c_float), intent(in) :: f2
    real(c_float), intent(in) :: f3
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: v
    real(c_float), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pressure_alpha_f32(family, form, f1, f2, f3, comp, t, v, out, &
        detail)
  end function cubiceos_pressure_alpha_f32

  function cubiceos_z_alpha_f32(family, form, f1, f2, f3, comp, t, p, phase, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    integer(c_int32_t), intent(in) :: form
    real(c_float), intent(in) :: f1
    real(c_float), intent(in) :: f2
    real(c_float), intent(in) :: f3
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    integer(c_int32_t), intent(in) :: phase
    real(c_float), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_z_alpha_f32(family, form, f1, f2, f3, comp, t, p, phase, out, &
        detail)
  end function cubiceos_z_alpha_f32

  function cubiceos_ln_phi_alpha_f32(family, form, f1, f2, f3, comp, t, p, phase, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: family
    integer(c_int32_t), intent(in) :: form
    real(c_float), intent(in) :: f1
    real(c_float), intent(in) :: f2
    real(c_float), intent(in) :: f3
    type(rm_cubiceos_component_f32), intent(in) :: comp
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    integer(c_int32_t), intent(in) :: phase
    real(c_float), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_ln_phi_alpha_f32(family, form, f1, f2, f3, comp, t, p, phase, out, &
        detail)
  end function cubiceos_ln_phi_alpha_f32

  function cubiceos_mixture_pressure_alpha_f32(mixture, forms, x, t, v, out, detail) result(stat)
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: forms(:)
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: v
    real(c_float), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_mixture_pressure_alpha_f32(mixture, forms, int(size(forms), c_size_t), x, int(size(x), c_size_t), t, v, out, &
        detail)
  end function cubiceos_mixture_pressure_alpha_f32

  function cubiceos_mixture_z_alpha_f32(mixture, forms, x, t, p, phase, out, detail) result(stat)
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: forms(:)
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    integer(c_int32_t), intent(in) :: phase
    real(c_float), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_mixture_z_alpha_f32(mixture, forms, int(size(forms), c_size_t), x, int(size(x), c_size_t), t, p, phase, out, &
        detail)
  end function cubiceos_mixture_z_alpha_f32

  function cubiceos_mixture_ln_phi_alpha_f32(mixture, forms, x, t, p, phase, out, detail) result(stat)
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: forms(:)
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    integer(c_int32_t), intent(in) :: phase
    real(c_float), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_mixture_ln_phi_alpha_f32(mixture, forms, int(size(forms), c_size_t), x, int(size(x), c_size_t), t, p, phase, out, int(size(out), c_size_t), &
        detail)
  end function cubiceos_mixture_ln_phi_alpha_f32

  function cubiceos_ge_params_f32(method, family, comps, ka, kb, kc, x, t, ge, ln_gamma, out, detail) result(stat)
    integer(c_int32_t), intent(in) :: method
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_f32), intent(in), contiguous :: comps(:)
    real(c_float), intent(in), contiguous :: ka(:)
    real(c_float), intent(in), contiguous :: kb(:)
    real(c_float), intent(in), contiguous :: kc(:)
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: ge
    real(c_float), intent(in), contiguous :: ln_gamma(:)
    real(c_float), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 2) then
      return
    end if
    stat = c_cubiceos_ge_params_f32(method, family, comps, int(size(comps), c_size_t), ka, kb, kc, int(size(ka), c_size_t), x, int(size(x), c_size_t), t, ge, ln_gamma, int(size(ln_gamma), c_size_t), out, &
        detail)
  end function cubiceos_ge_params_f32

  function cubiceos_ge_ln_phi_f32(method, family, comps, ka, kb, kc, x, t, p, phase, ge, ln_gamma, out, &
        detail) result(stat)
    integer(c_int32_t), intent(in) :: method
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_f32), intent(in), contiguous :: comps(:)
    real(c_float), intent(in), contiguous :: ka(:)
    real(c_float), intent(in), contiguous :: kb(:)
    real(c_float), intent(in), contiguous :: kc(:)
    real(c_float), intent(in), contiguous :: x(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    integer(c_int32_t), intent(in) :: phase
    real(c_float), intent(in) :: ge
    real(c_float), intent(in), contiguous :: ln_gamma(:)
    real(c_float), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_ge_ln_phi_f32(method, family, comps, int(size(comps), c_size_t), ka, kb, kc, int(size(ka), c_size_t), x, int(size(x), c_size_t), t, p, phase, ge, ln_gamma, int(size(ln_gamma), c_size_t), out, int(size(out), c_size_t), &
        detail)
  end function cubiceos_ge_ln_phi_f32

  function cubiceos_kij_value_f32(n, ka, kb, kc, i, j, t, out, detail) result(stat)
    integer(c_size_t), intent(in) :: n
    real(c_float), intent(in), contiguous :: ka(:)
    real(c_float), intent(in), contiguous :: kb(:)
    real(c_float), intent(in), contiguous :: kc(:)
    integer(c_size_t), intent(in) :: i
    integer(c_size_t), intent(in) :: j
    real(c_float), intent(in) :: t
    real(c_float), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_kij_value_f32(n, ka, kb, kc, int(size(ka), c_size_t), i, j, t, out, &
        detail)
  end function cubiceos_kij_value_f32

  function cubiceos_pt_flash_stable_f32(mixture, z, t, p, x, y, out, detail) result(stat)
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: p
    real(c_float), intent(inout), contiguous :: x(:)
    real(c_float), intent(inout), contiguous :: y(:)
    type(rm_cubiceos_flash_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_pt_flash_stable_f32(mixture, z, int(size(z), c_size_t), t, p, x, y, int(min(size(x), size(y)), c_size_t), out, &
        detail)
  end function cubiceos_pt_flash_stable_f32

end module ricemath_cubiceos
