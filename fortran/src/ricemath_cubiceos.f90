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
  public :: cubiceos_phase_envelope_size
  public :: cubiceos_version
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
  public :: cubiceos_ph_flash
  public :: cubiceos_ps_flash
  public :: cubiceos_critical_point
  public :: cubiceos_critical_point_from
  public :: cubiceos_phase_envelope
  public :: cubiceos_phase_envelope_with_options
  public :: cubiceos_full_phase_envelope
  public :: cubiceos_ph_flash_f32
  public :: cubiceos_ps_flash_f32
  public :: cubiceos_critical_point_f32
  public :: cubiceos_critical_point_from_f32
  public :: cubiceos_phase_envelope_f32
  public :: cubiceos_phase_envelope_with_options_f32
  public :: cubiceos_full_phase_envelope_f32
  public :: cubiceos_text

  interface
    function c_cubiceos_phase_envelope_size(n, points, lengths, detail) &
        bind(c, name="rm_cubiceos_phase_envelope_size") result(stat)
      import :: c_size_t, c_int32_t, rm_cubiceos_error_detail
      integer(c_size_t), value :: n, points
      integer(c_size_t), intent(inout) :: lengths(2)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_phase_envelope_size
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
    function c_cubiceos_mixture_ln_phi_alpha(mixture, forms, forms_len, x, x_len, t, p, phase, out, &
        out_len, detail) &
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
    function c_cubiceos_ge_params_f32(method, family, comps, comps_len, ka, kb, kc, k_len, x, x_len, t, &
        ge, ln_gamma, ln_gamma_len, out, detail) &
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
    function c_cubiceos_ge_ln_phi_f32(method, family, comps, comps_len, ka, kb, kc, k_len, x, x_len, t, &
        p, phase, ge, ln_gamma, ln_gamma_len, out, out_len, detail) &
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
    function c_cubiceos_ph_flash(mixture, z, z_len, coefficients, coefficients_len, reference, &
        reference_len, p, target, t_min, t_max, x, y, xy_len, t_out, out, detail) &
        bind(c, name="rm_cubiceos_ph_flash") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), intent(in) :: coefficients(*)
      integer(c_size_t), value :: coefficients_len
      real(c_double), intent(in) :: reference(*)
      integer(c_size_t), value :: reference_len
      real(c_double), value :: p
      real(c_double), value :: target
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), intent(inout) :: x(*)
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      real(c_double), intent(inout) :: t_out
      type(rm_cubiceos_flash), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ph_flash
    function c_cubiceos_ps_flash(mixture, z, z_len, coefficients, coefficients_len, reference, &
        reference_len, p, target, t_min, t_max, x, y, xy_len, t_out, out, detail) &
        bind(c, name="rm_cubiceos_ps_flash") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), intent(in) :: coefficients(*)
      integer(c_size_t), value :: coefficients_len
      real(c_double), intent(in) :: reference(*)
      integer(c_size_t), value :: reference_len
      real(c_double), value :: p
      real(c_double), value :: target
      real(c_double), value :: t_min
      real(c_double), value :: t_max
      real(c_double), intent(inout) :: x(*)
      real(c_double), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      real(c_double), intent(inout) :: t_out
      type(rm_cubiceos_flash), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ps_flash
    function c_cubiceos_critical_point(mixture, z, z_len, out, detail) &
        bind(c, name="rm_cubiceos_critical_point") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_critical_point
    function c_cubiceos_critical_point_from(mixture, z, z_len, t_guess, v_guess, out, detail) &
        bind(c, name="rm_cubiceos_critical_point_from") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t_guess
      real(c_double), value :: v_guess
      real(c_double), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_critical_point_from
    function c_cubiceos_phase_envelope(mixture, z, z_len, t, points, points_len, incipient, &
        incipient_len, sizes, detail) &
        bind(c, name="rm_cubiceos_phase_envelope") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t
      real(c_double), intent(inout) :: points(*)
      integer(c_size_t), value :: points_len
      real(c_double), intent(inout) :: incipient(*)
      integer(c_size_t), value :: incipient_len
      integer(c_size_t), intent(inout) :: sizes(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_phase_envelope
    function c_cubiceos_phase_envelope_with_options(mixture, z, z_len, t, branch, step, npoints, &
        points, points_len, incipient, incipient_len, sizes, detail) &
        bind(c, name="rm_cubiceos_phase_envelope_with_options") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t
      integer(c_int32_t), value :: branch
      real(c_double), value :: step
      integer(c_size_t), value :: npoints
      real(c_double), intent(inout) :: points(*)
      integer(c_size_t), value :: points_len
      real(c_double), intent(inout) :: incipient(*)
      integer(c_size_t), value :: incipient_len
      integer(c_size_t), intent(inout) :: sizes(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_phase_envelope_with_options
    function c_cubiceos_full_phase_envelope(mixture, z, z_len, t, step, npoints, points, &
        points_len, incipient, incipient_len, sizes, values, detail) &
        bind(c, name="rm_cubiceos_full_phase_envelope") result(stat)
      import
      type(rm_cubiceos_mixture), intent(in) :: mixture
      real(c_double), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_double), value :: t
      real(c_double), value :: step
      integer(c_size_t), value :: npoints
      real(c_double), intent(inout) :: points(*)
      integer(c_size_t), value :: points_len
      real(c_double), intent(inout) :: incipient(*)
      integer(c_size_t), value :: incipient_len
      integer(c_size_t), intent(inout) :: sizes(*)
      real(c_double), intent(inout) :: values(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_full_phase_envelope
    function c_cubiceos_ph_flash_f32(mixture, z, z_len, coefficients, coefficients_len, reference, &
        reference_len, p, target, t_min, t_max, x, y, xy_len, t_out, out, detail) &
        bind(c, name="rm_cubiceos_ph_flash_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), intent(in) :: coefficients(*)
      integer(c_size_t), value :: coefficients_len
      real(c_float), intent(in) :: reference(*)
      integer(c_size_t), value :: reference_len
      real(c_float), value :: p
      real(c_float), value :: target
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), intent(inout) :: x(*)
      real(c_float), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      real(c_float), intent(inout) :: t_out
      type(rm_cubiceos_flash_f32), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ph_flash_f32
    function c_cubiceos_ps_flash_f32(mixture, z, z_len, coefficients, coefficients_len, reference, &
        reference_len, p, target, t_min, t_max, x, y, xy_len, t_out, out, detail) &
        bind(c, name="rm_cubiceos_ps_flash_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), intent(in) :: coefficients(*)
      integer(c_size_t), value :: coefficients_len
      real(c_float), intent(in) :: reference(*)
      integer(c_size_t), value :: reference_len
      real(c_float), value :: p
      real(c_float), value :: target
      real(c_float), value :: t_min
      real(c_float), value :: t_max
      real(c_float), intent(inout) :: x(*)
      real(c_float), intent(inout) :: y(*)
      integer(c_size_t), value :: xy_len
      real(c_float), intent(inout) :: t_out
      type(rm_cubiceos_flash_f32), intent(inout) :: out
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ps_flash_f32
    function c_cubiceos_critical_point_f32(mixture, z, z_len, out, detail) &
        bind(c, name="rm_cubiceos_critical_point_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_critical_point_f32
    function c_cubiceos_critical_point_from_f32(mixture, z, z_len, t_guess, v_guess, out, detail) &
        bind(c, name="rm_cubiceos_critical_point_from_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t_guess
      real(c_float), value :: v_guess
      real(c_float), intent(inout) :: out(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_critical_point_from_f32
    function c_cubiceos_phase_envelope_f32(mixture, z, z_len, t, points, points_len, incipient, &
        incipient_len, sizes, detail) &
        bind(c, name="rm_cubiceos_phase_envelope_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t
      real(c_float), intent(inout) :: points(*)
      integer(c_size_t), value :: points_len
      real(c_float), intent(inout) :: incipient(*)
      integer(c_size_t), value :: incipient_len
      integer(c_size_t), intent(inout) :: sizes(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_phase_envelope_f32
    function c_cubiceos_phase_envelope_with_options_f32(mixture, z, z_len, t, branch, step, &
        npoints, points, points_len, incipient, incipient_len, sizes, detail) &
        bind(c, name="rm_cubiceos_phase_envelope_with_options_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t
      integer(c_int32_t), value :: branch
      real(c_float), value :: step
      integer(c_size_t), value :: npoints
      real(c_float), intent(inout) :: points(*)
      integer(c_size_t), value :: points_len
      real(c_float), intent(inout) :: incipient(*)
      integer(c_size_t), value :: incipient_len
      integer(c_size_t), intent(inout) :: sizes(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_phase_envelope_with_options_f32
    function c_cubiceos_full_phase_envelope_f32(mixture, z, z_len, t, step, npoints, points, &
        points_len, incipient, incipient_len, sizes, values, detail) &
        bind(c, name="rm_cubiceos_full_phase_envelope_f32") result(stat)
      import
      type(rm_cubiceos_mixture_f32), intent(in) :: mixture
      real(c_float), intent(in) :: z(*)
      integer(c_size_t), value :: z_len
      real(c_float), value :: t
      real(c_float), value :: step
      integer(c_size_t), value :: npoints
      real(c_float), intent(inout) :: points(*)
      integer(c_size_t), value :: points_len
      real(c_float), intent(inout) :: incipient(*)
      integer(c_size_t), value :: incipient_len
      integer(c_size_t), intent(inout) :: sizes(*)
      real(c_float), intent(inout) :: values(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_full_phase_envelope_f32
  end interface

! BEGIN GENERATED UNCERTAIN SPEC (tools/gen_fortran_uncertain.py)
  type, bind(c), public :: rm_cubiceos_measured
    real(c_double) :: value
    real(c_double) :: std_dev
  end type rm_cubiceos_measured
  type, bind(c), public :: rm_cubiceos_component_u
    type(rm_cubiceos_measured) :: tc
    type(rm_cubiceos_measured) :: pc
    type(rm_cubiceos_measured) :: omega
  end type rm_cubiceos_component_u
  type, public :: rm_cubiceos_measured_out
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    integer(c_int32_t) :: note = 0
    real(c_double), allocatable :: gradient(:)
  end type rm_cubiceos_measured_out
  type, bind(c), public :: rm_cubiceos_measured_f32
    real(c_float) :: value
    real(c_float) :: std_dev
  end type rm_cubiceos_measured_f32
  type, bind(c), public :: rm_cubiceos_component_f32_u
    type(rm_cubiceos_measured_f32) :: tc
    type(rm_cubiceos_measured_f32) :: pc
    type(rm_cubiceos_measured_f32) :: omega
  end type rm_cubiceos_component_f32_u
  type, public :: rm_cubiceos_measured_out_f32
    real(c_float) :: value = 0
    real(c_float) :: std_dev = 0
    integer(c_int32_t) :: note = 0
    real(c_float), allocatable :: gradient(:)
  end type rm_cubiceos_measured_out_f32
  integer(c_int32_t), parameter, public :: CUBICEOS_BAD_STD_DEV = 7
  integer(c_int32_t), parameter, public :: CUBICEOS_BAD_CORRELATION = 8
  integer(c_int32_t), parameter, public :: CUBICEOS_UNAVAILABLE = 9
  integer(c_int32_t), parameter, public :: CUBICEOS_NOTE_NEAR_LIMIT = 1
  integer(c_int32_t), parameter, public :: CUBICEOS_NOTE_UNAVAILABLE = 2
  public :: cubiceos_exact, cubiceos_exact_f32, cubiceos_note_text
  public :: cubiceos_note_kind, cubiceos_note_input
  interface cubiceos_m_factor
    module procedure cubiceos_m_factor, cubiceos_m_factor_u
  end interface cubiceos_m_factor
  interface cubiceos_m_factor_f32
    module procedure cubiceos_m_factor_f32, cubiceos_m_factor_f32_u
  end interface cubiceos_m_factor_f32
  interface cubiceos_alpha
    module procedure cubiceos_alpha, cubiceos_alpha_u
  end interface cubiceos_alpha
  interface cubiceos_alpha_f32
    module procedure cubiceos_alpha_f32, cubiceos_alpha_f32_u
  end interface cubiceos_alpha_f32
  interface cubiceos_pure_a
    module procedure cubiceos_pure_a, cubiceos_pure_a_u
  end interface cubiceos_pure_a
  interface cubiceos_pure_a_f32
    module procedure cubiceos_pure_a_f32, cubiceos_pure_a_f32_u
  end interface cubiceos_pure_a_f32
  interface cubiceos_pure_da_dt
    module procedure cubiceos_pure_da_dt, cubiceos_pure_da_dt_u
  end interface cubiceos_pure_da_dt
  interface cubiceos_pure_da_dt_f32
    module procedure cubiceos_pure_da_dt_f32, cubiceos_pure_da_dt_f32_u
  end interface cubiceos_pure_da_dt_f32
  interface cubiceos_pure_b
    module procedure cubiceos_pure_b, cubiceos_pure_b_u
  end interface cubiceos_pure_b
  interface cubiceos_pure_b_f32
    module procedure cubiceos_pure_b_f32, cubiceos_pure_b_f32_u
  end interface cubiceos_pure_b_f32
  interface cubiceos_wilson_k
    module procedure cubiceos_wilson_k, cubiceos_wilson_k_u
  end interface cubiceos_wilson_k
  interface cubiceos_wilson_k_f32
    module procedure cubiceos_wilson_k_f32, cubiceos_wilson_k_f32_u
  end interface cubiceos_wilson_k_f32
  interface cubiceos_wilson_ln_k
    module procedure cubiceos_wilson_ln_k, cubiceos_wilson_ln_k_u
  end interface cubiceos_wilson_ln_k
  interface cubiceos_wilson_ln_k_f32
    module procedure cubiceos_wilson_ln_k_f32, cubiceos_wilson_ln_k_f32_u
  end interface cubiceos_wilson_ln_k_f32
  interface cubiceos_wilson_pressure
    module procedure cubiceos_wilson_pressure, cubiceos_wilson_pressure_u
  end interface cubiceos_wilson_pressure
  interface cubiceos_wilson_pressure_f32
    module procedure cubiceos_wilson_pressure_f32, cubiceos_wilson_pressure_f32_u
  end interface cubiceos_wilson_pressure_f32
  interface cubiceos_ln_phi_shift
    module procedure cubiceos_ln_phi_shift, cubiceos_ln_phi_shift_u
  end interface cubiceos_ln_phi_shift
  interface cubiceos_ln_phi_shift_f32
    module procedure cubiceos_ln_phi_shift_f32, cubiceos_ln_phi_shift_f32_u
  end interface cubiceos_ln_phi_shift_f32
  interface cubiceos_z_roots
    module procedure cubiceos_z_roots, cubiceos_z_roots_u
  end interface cubiceos_z_roots
  interface cubiceos_z_roots_f32
    module procedure cubiceos_z_roots_f32, cubiceos_z_roots_f32_u
  end interface cubiceos_z_roots_f32
  interface cubiceos_z_phase
    module procedure cubiceos_z_phase, cubiceos_z_phase_u
  end interface cubiceos_z_phase
  interface cubiceos_z_phase_f32
    module procedure cubiceos_z_phase_f32, cubiceos_z_phase_f32_u
  end interface cubiceos_z_phase_f32
  interface cubiceos_alpha_derivs
    module procedure cubiceos_alpha_derivs, cubiceos_alpha_derivs_u
  end interface cubiceos_alpha_derivs
  interface cubiceos_alpha_derivs_f32
    module procedure cubiceos_alpha_derivs_f32, cubiceos_alpha_derivs_f32_u
  end interface cubiceos_alpha_derivs_f32
  interface cubiceos_pure_a_derivs
    module procedure cubiceos_pure_a_derivs, cubiceos_pure_a_derivs_u
  end interface cubiceos_pure_a_derivs
  interface cubiceos_pure_a_derivs_f32
    module procedure cubiceos_pure_a_derivs_f32, cubiceos_pure_a_derivs_f32_u
  end interface cubiceos_pure_a_derivs_f32
  interface cubiceos_pressure_alpha
    module procedure cubiceos_pressure_alpha, cubiceos_pressure_alpha_u
  end interface cubiceos_pressure_alpha
  interface cubiceos_pressure_alpha_f32
    module procedure cubiceos_pressure_alpha_f32, cubiceos_pressure_alpha_f32_u
  end interface cubiceos_pressure_alpha_f32
  interface cubiceos_z_alpha
    module procedure cubiceos_z_alpha, cubiceos_z_alpha_u
  end interface cubiceos_z_alpha
  interface cubiceos_z_alpha_f32
    module procedure cubiceos_z_alpha_f32, cubiceos_z_alpha_f32_u
  end interface cubiceos_z_alpha_f32
  interface cubiceos_ln_phi_alpha
    module procedure cubiceos_ln_phi_alpha, cubiceos_ln_phi_alpha_u
  end interface cubiceos_ln_phi_alpha
  interface cubiceos_ln_phi_alpha_f32
    module procedure cubiceos_ln_phi_alpha_f32, cubiceos_ln_phi_alpha_f32_u
  end interface cubiceos_ln_phi_alpha_f32
  interface cubiceos_saturation_pressure
    module procedure cubiceos_saturation_pressure, cubiceos_saturation_pressure_u
  end interface cubiceos_saturation_pressure
  interface cubiceos_saturation_pressure_f32
    module procedure cubiceos_saturation_pressure_f32, cubiceos_saturation_pressure_f32_u
  end interface cubiceos_saturation_pressure_f32
  interface cubiceos_saturation_z
    module procedure cubiceos_saturation_z, cubiceos_saturation_z_u
  end interface cubiceos_saturation_z
  interface cubiceos_saturation_z_f32
    module procedure cubiceos_saturation_z_f32, cubiceos_saturation_z_f32_u
  end interface cubiceos_saturation_z_f32
  interface cubiceos_saturation_temperature
    module procedure cubiceos_saturation_temperature, cubiceos_saturation_temperature_u
  end interface cubiceos_saturation_temperature
  interface cubiceos_saturation_temperature_f32
    module procedure cubiceos_saturation_temperature_f32, cubiceos_saturation_temperature_f32_u
  end interface cubiceos_saturation_temperature_f32
  interface
    function c_cubiceos_m_factor_propagate(family, value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_m_factor_propagate") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_m_factor_propagate
    function c_cubiceos_m_factor_f32_propagate(family, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_m_factor_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_m_factor_f32_propagate
    function c_cubiceos_alpha_propagate(family, value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_alpha_propagate") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_alpha_propagate
    function c_cubiceos_alpha_f32_propagate(family, value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_alpha_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_alpha_f32_propagate
    function c_cubiceos_pure_a_propagate(family, value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_pure_a_propagate") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_a_propagate
    function c_cubiceos_pure_a_f32_propagate(family, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_pure_a_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_a_f32_propagate
    function c_cubiceos_pure_da_dt_propagate(family, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_pure_da_dt_propagate") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_da_dt_propagate
    function c_cubiceos_pure_da_dt_f32_propagate(family, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_pure_da_dt_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_da_dt_f32_propagate
    function c_cubiceos_pure_b_propagate(family, value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_pure_b_propagate") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_b_propagate
    function c_cubiceos_pure_b_f32_propagate(family, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_pure_b_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_b_f32_propagate
    function c_cubiceos_wilson_k_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_wilson_k_propagate") result(stat)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_k_propagate
    function c_cubiceos_wilson_k_f32_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_wilson_k_propagate_f32") result(stat)
      import
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_k_f32_propagate
    function c_cubiceos_wilson_ln_k_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_wilson_ln_k_propagate") result(stat)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_ln_k_propagate
    function c_cubiceos_wilson_ln_k_f32_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_wilson_ln_k_propagate_f32") result(stat)
      import
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_ln_k_f32_propagate
    function c_cubiceos_wilson_pressure_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_wilson_pressure_propagate") result(stat)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_pressure_propagate
    function c_cubiceos_wilson_pressure_f32_propagate(value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_wilson_pressure_propagate_f32") result(stat)
      import
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_wilson_pressure_f32_propagate
    function c_cubiceos_ln_phi_shift_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_ln_phi_shift_propagate") result(stat)
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi_shift_propagate
    function c_cubiceos_ln_phi_shift_f32_propagate(value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_ln_phi_shift_propagate_f32") result(stat)
      import
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi_shift_f32_propagate
    function c_cubiceos_z_roots_propagate(family, value, std_dev, corr, out_value, out_std_dev, &
        out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_z_roots_propagate") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_roots_propagate
    function c_cubiceos_z_roots_f32_propagate(family, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_z_roots_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_roots_f32_propagate
    function c_cubiceos_z_phase_propagate(family, phase, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_z_phase_propagate") result(stat)
      import
      integer(c_int32_t), value :: family, phase
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_phase_propagate
    function c_cubiceos_z_phase_f32_propagate(family, phase, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_z_phase_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family, phase
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_phase_f32_propagate
    function c_cubiceos_alpha_derivs_propagate(form, f1, f2, f3, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_alpha_derivs_propagate") result(stat)
      import
      integer(c_int32_t), value :: form
      real(c_double), value :: f1, f2, f3
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_alpha_derivs_propagate
    function c_cubiceos_alpha_derivs_f32_propagate(form, f1, f2, f3, value, std_dev, corr, &
        out_value, out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_alpha_derivs_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: form
      real(c_float), value :: f1, f2, f3
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_alpha_derivs_f32_propagate
    function c_cubiceos_pure_a_derivs_propagate(family, form, f1, f2, f3, value, std_dev, corr, &
        out_value, out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_pure_a_derivs_propagate") result(stat)
      import
      integer(c_int32_t), value :: family, form
      real(c_double), value :: f1, f2, f3
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_a_derivs_propagate
    function c_cubiceos_pure_a_derivs_f32_propagate(family, form, f1, f2, f3, value, std_dev, &
        corr, out_value, out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_pure_a_derivs_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family, form
      real(c_float), value :: f1, f2, f3
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pure_a_derivs_f32_propagate
    function c_cubiceos_pressure_alpha_propagate(family, form, f1, f2, f3, value, std_dev, corr, &
        out_value, out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_pressure_alpha_propagate") result(stat)
      import
      integer(c_int32_t), value :: family, form
      real(c_double), value :: f1, f2, f3
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pressure_alpha_propagate
    function c_cubiceos_pressure_alpha_f32_propagate(family, form, f1, f2, f3, value, std_dev, &
        corr, out_value, out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_pressure_alpha_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family, form
      real(c_float), value :: f1, f2, f3
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_pressure_alpha_f32_propagate
    function c_cubiceos_z_alpha_propagate(family, form, f1, f2, f3, phase, value, std_dev, corr, &
        out_value, out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_z_alpha_propagate") result(stat)
      import
      integer(c_int32_t), value :: family, form, phase
      real(c_double), value :: f1, f2, f3
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_alpha_propagate
    function c_cubiceos_z_alpha_f32_propagate(family, form, f1, f2, f3, phase, value, std_dev, &
        corr, out_value, out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_z_alpha_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family, form, phase
      real(c_float), value :: f1, f2, f3
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_z_alpha_f32_propagate
    function c_cubiceos_ln_phi_alpha_propagate(family, form, f1, f2, f3, phase, value, std_dev, &
        corr, out_value, out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_ln_phi_alpha_propagate") result(stat)
      import
      integer(c_int32_t), value :: family, form, phase
      real(c_double), value :: f1, f2, f3
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi_alpha_propagate
    function c_cubiceos_ln_phi_alpha_f32_propagate(family, form, f1, f2, f3, phase, value, &
        std_dev, corr, out_value, out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_ln_phi_alpha_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family, form, phase
      real(c_float), value :: f1, f2, f3
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_ln_phi_alpha_f32_propagate
    function c_cubiceos_saturation_pressure_propagate(family, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_saturation_pressure_propagate") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_pressure_propagate
    function c_cubiceos_saturation_pressure_f32_propagate(family, value, std_dev, corr, &
        out_value, out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_saturation_pressure_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_pressure_f32_propagate
    function c_cubiceos_saturation_z_propagate(family, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_saturation_z_propagate") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_z_propagate
    function c_cubiceos_saturation_z_f32_propagate(family, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_saturation_z_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_z_f32_propagate
    function c_cubiceos_saturation_temperature_propagate(family, value, std_dev, corr, out_value, &
        out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_saturation_temperature_propagate") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_double), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_double), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_temperature_propagate
    function c_cubiceos_saturation_temperature_f32_propagate(family, value, std_dev, corr, &
        out_value, out_std_dev, out_grad, out_note, detail) &
        bind(c, name="rm_cubiceos_saturation_temperature_propagate_f32") result(stat)
      import
      integer(c_int32_t), value :: family
      real(c_float), intent(in) :: value(*), std_dev(*)
      type(c_ptr), value :: corr
      real(c_float), intent(inout) :: out_value(*), out_std_dev(*), out_grad(*)
      integer(c_int32_t), intent(inout) :: out_note(*)
      type(rm_cubiceos_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: stat
    end function c_cubiceos_saturation_temperature_f32_propagate
    function c_cubiceos_note_text(note) bind(c, name="rm_cubiceos_note_text") &
      result(text)
      import
      integer(c_int32_t), value :: note
      type(c_ptr) :: text
    end function c_cubiceos_note_text
  end interface
! END GENERATED UNCERTAIN SPEC
contains
  !> Required real buffer lengths for points and incipient compositions.
  function cubiceos_phase_envelope_size(n, points, lengths, detail) result(stat)
    integer(c_size_t), intent(in) :: n, points
    integer(c_size_t), intent(inout) :: lengths(2)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat

    stat = c_cubiceos_phase_envelope_size(n, points, lengths, detail)
  end function cubiceos_phase_envelope_size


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
    stat = c_cubiceos_mixture_pressure_alpha(mixture, forms, int(size(forms), c_size_t), x, &
        int(size(x), c_size_t), t, v, out, &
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
    stat = c_cubiceos_mixture_z_alpha(mixture, forms, int(size(forms), c_size_t), x, &
        int(size(x), c_size_t), t, p, phase, out, &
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
    stat = c_cubiceos_mixture_ln_phi_alpha(mixture, forms, int(size(forms), c_size_t), x, &
        int(size(x), c_size_t), t, p, phase, out, int(size(out), c_size_t), &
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
    stat = c_cubiceos_ge_params(method, family, comps, int(size(comps), c_size_t), ka, kb, kc, &
        int(size(ka), c_size_t), x, int(size(x), c_size_t), t, ge, ln_gamma, &
        int(size(ln_gamma), c_size_t), out, &
        detail)
  end function cubiceos_ge_params

  function cubiceos_ge_ln_phi(method, family, comps, ka, kb, kc, x, t, p, phase, ge, ln_gamma, out, &
        detail) result(stat)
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
    stat = c_cubiceos_ge_ln_phi(method, family, comps, int(size(comps), c_size_t), ka, kb, kc, &
        int(size(ka), c_size_t), x, int(size(x), c_size_t), t, p, phase, ge, ln_gamma, &
        int(size(ln_gamma), c_size_t), out, int(size(out), c_size_t), &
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
    stat = c_cubiceos_pt_flash_stable(mixture, z, int(size(z), c_size_t), t, p, x, y, &
        int(min(size(x), size(y)), c_size_t), out, &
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
    stat = c_cubiceos_mixture_pressure_alpha_f32(mixture, forms, int(size(forms), c_size_t), x, &
        int(size(x), c_size_t), t, v, out, &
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
    stat = c_cubiceos_mixture_z_alpha_f32(mixture, forms, int(size(forms), c_size_t), x, &
        int(size(x), c_size_t), t, p, phase, out, &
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
    stat = c_cubiceos_mixture_ln_phi_alpha_f32(mixture, forms, int(size(forms), c_size_t), x, &
        int(size(x), c_size_t), t, p, phase, out, int(size(out), c_size_t), &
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
    stat = c_cubiceos_ge_params_f32(method, family, comps, int(size(comps), c_size_t), ka, kb, kc, &
        int(size(ka), c_size_t), x, int(size(x), c_size_t), t, ge, ln_gamma, &
        int(size(ln_gamma), c_size_t), out, &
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
    stat = c_cubiceos_ge_ln_phi_f32(method, family, comps, int(size(comps), c_size_t), ka, kb, kc, &
        int(size(ka), c_size_t), x, int(size(x), c_size_t), t, p, phase, ge, ln_gamma, &
        int(size(ln_gamma), c_size_t), out, int(size(out), c_size_t), &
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
    stat = c_cubiceos_pt_flash_stable_f32(mixture, z, int(size(z), c_size_t), t, p, x, y, &
        int(min(size(x), size(y)), c_size_t), out, &
        detail)
  end function cubiceos_pt_flash_stable_f32
! BEGIN GENERATED UNCERTAIN PROCEDURES (tools/gen_fortran_uncertain.py)

  function cubiceos_exact(value) result(measured)
    real(c_double), intent(in) :: value
    type(rm_cubiceos_measured) :: measured
    measured = rm_cubiceos_measured(value, 0.0_c_double)
  end function cubiceos_exact

  subroutine flatten(n, corr, flat, cptr)
    integer, intent(in) :: n
    real(c_double), intent(in), optional :: corr(:, :)
    real(c_double), intent(inout), target :: flat(*)
    type(c_ptr), intent(out) :: cptr
    integer :: i
    cptr = c_null_ptr
    if (.not. present(corr)) return
    if (size(corr, 1) /= n .or. size(corr, 2) /= n) return
    do i = 1, n
      flat((i - 1) * n + 1:i * n) = corr(i, :)
    end do
    cptr = c_loc(flat(1))
  end subroutine flatten

  subroutine fill_out(k, n, out_value, out_std_dev, out_grad, out_note, o)
    integer, intent(in) :: k, n
    real(c_double), intent(in) :: out_value(*), out_std_dev(*), out_grad(*)
    integer(c_int32_t), intent(in) :: out_note(*)
    type(rm_cubiceos_measured_out), intent(inout) :: o
    o%value = out_value(k)
    o%std_dev = out_std_dev(k)
    o%note = out_note(k)
    o%gradient = out_grad((k - 1) * n + 1:k * n)
  end subroutine fill_out

  subroutine fill_outs(m, n, out_value, out_std_dev, out_grad, out_note, o)
    integer, intent(in) :: m, n
    real(c_double), intent(in) :: out_value(*), out_std_dev(*), out_grad(*)
    integer(c_int32_t), intent(in) :: out_note(*)
    type(rm_cubiceos_measured_out), intent(inout) :: o(:)
    integer :: k
    do k = 1, m
      call fill_out(k, n, out_value, out_std_dev, out_grad, out_note, o(k))
    end do
  end subroutine fill_outs

  function cubiceos_exact_f32(value) result(measured)
    real(c_float), intent(in) :: value
    type(rm_cubiceos_measured_f32) :: measured
    measured = rm_cubiceos_measured_f32(value, 0.0_c_float)
  end function cubiceos_exact_f32

  subroutine flatten_f32(n, corr, flat, cptr)
    integer, intent(in) :: n
    real(c_float), intent(in), optional :: corr(:, :)
    real(c_float), intent(inout), target :: flat(*)
    type(c_ptr), intent(out) :: cptr
    integer :: i
    cptr = c_null_ptr
    if (.not. present(corr)) return
    if (size(corr, 1) /= n .or. size(corr, 2) /= n) return
    do i = 1, n
      flat((i - 1) * n + 1:i * n) = corr(i, :)
    end do
    cptr = c_loc(flat(1))
  end subroutine flatten_f32

  subroutine fill_out_f32(k, n, out_value, out_std_dev, out_grad, out_note, o)
    integer, intent(in) :: k, n
    real(c_float), intent(in) :: out_value(*), out_std_dev(*), out_grad(*)
    integer(c_int32_t), intent(in) :: out_note(*)
    type(rm_cubiceos_measured_out_f32), intent(inout) :: o
    o%value = out_value(k)
    o%std_dev = out_std_dev(k)
    o%note = out_note(k)
    o%gradient = out_grad((k - 1) * n + 1:k * n)
  end subroutine fill_out_f32

  subroutine fill_outs_f32(m, n, out_value, out_std_dev, out_grad, out_note, o)
    integer, intent(in) :: m, n
    real(c_float), intent(in) :: out_value(*), out_std_dev(*), out_grad(*)
    integer(c_int32_t), intent(in) :: out_note(*)
    type(rm_cubiceos_measured_out_f32), intent(inout) :: o(:)
    integer :: k
    do k = 1, m
      call fill_out_f32(k, n, out_value, out_std_dev, out_grad, out_note, o(k))
    end do
  end subroutine fill_outs_f32

  function cubiceos_note_text(note) result(text)
    integer(c_int32_t), intent(in) :: note
    character(len=:), allocatable :: text
    text = from_c(c_cubiceos_note_text(note))
  end function cubiceos_note_text

  pure function cubiceos_note_kind(note) result(kind)
    integer(c_int32_t), intent(in) :: note
    integer(c_int32_t) :: kind
    kind = iand(note, 255_c_int32_t)
  end function cubiceos_note_kind

  !> One-based input position that a note names, 0 for no input.
  pure function cubiceos_note_input(note) result(position)
    integer(c_int32_t), intent(in) :: note
    integer(c_int32_t) :: position
    position = note / 256_c_int32_t
  end function cubiceos_note_input

  function cubiceos_m_factor_u(family, omega, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_measured), intent(in) :: omega
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(1), std_dev(1), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(1), out_grad(1)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [omega%value]
    std_dev = [omega%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(1, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_m_factor_propagate(family, value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 1, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_m_factor_u

  function cubiceos_m_factor_f32_u(family, omega, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_measured_f32), intent(in) :: omega
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(1), std_dev(1), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(1), out_grad(1)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [omega%value]
    std_dev = [omega%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(1, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_m_factor_f32_propagate(family, value, std_dev, cptr, out_value, &
        out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 1, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_m_factor_f32_u

  function cubiceos_alpha_u(family, omega, tr, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_measured), intent(in) :: omega, tr
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(2), std_dev(2), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(4), out_grad(2)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [omega%value, tr%value]
    std_dev = [omega%std_dev, tr%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(2, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_alpha_propagate(family, value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 2, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_alpha_u

  function cubiceos_alpha_f32_u(family, omega, tr, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_measured_f32), intent(in) :: omega, tr
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(2), std_dev(2), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(4), out_grad(2)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [omega%value, tr%value]
    std_dev = [omega%std_dev, tr%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(2, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_alpha_f32_propagate(family, value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 2, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_alpha_f32_u

  function cubiceos_pure_a_u(family, comp, t, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured), intent(in) :: t
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(4), std_dev(4), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(16), out_grad(4)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_pure_a_propagate(family, value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_pure_a_u

  function cubiceos_pure_a_f32_u(family, comp, t, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_f32), intent(in) :: t
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(4), std_dev(4), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(16), out_grad(4)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_pure_a_f32_propagate(family, value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_pure_a_f32_u

  function cubiceos_pure_da_dt_u(family, comp, t, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured), intent(in) :: t
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(4), std_dev(4), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(16), out_grad(4)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_pure_da_dt_propagate(family, value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_pure_da_dt_u

  function cubiceos_pure_da_dt_f32_u(family, comp, t, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_f32), intent(in) :: t
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(4), std_dev(4), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(16), out_grad(4)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_pure_da_dt_f32_propagate(family, value, std_dev, cptr, out_value, &
        out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_pure_da_dt_f32_u

  function cubiceos_pure_b_u(family, comp, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(3), std_dev(3), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(9), out_grad(3)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(3, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_pure_b_propagate(family, value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 3, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_pure_b_u

  function cubiceos_pure_b_f32_u(family, comp, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(3), std_dev(3), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(9), out_grad(3)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(3, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_pure_b_f32_propagate(family, value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 3, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_pure_b_f32_u

  function cubiceos_wilson_k_u(comp, t, p, out, detail, corr) result(stat)
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured), intent(in) :: t, p
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(5), std_dev(5), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(25), out_grad(5)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value, p%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev, p%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(5, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_wilson_k_propagate(value, std_dev, cptr, out_value, out_std_dev, out_grad, &
        out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 5, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_wilson_k_u

  function cubiceos_wilson_k_f32_u(comp, t, p, out, detail, corr) result(stat)
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_f32), intent(in) :: t, p
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(5), std_dev(5), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(25), out_grad(5)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value, p%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev, p%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(5, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_wilson_k_f32_propagate(value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 5, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_wilson_k_f32_u

  function cubiceos_wilson_ln_k_u(comp, t, p, out, detail, corr) result(stat)
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured), intent(in) :: t, p
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(5), std_dev(5), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(25), out_grad(5)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value, p%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev, p%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(5, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_wilson_ln_k_propagate(value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 5, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_wilson_ln_k_u

  function cubiceos_wilson_ln_k_f32_u(comp, t, p, out, detail, corr) result(stat)
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_f32), intent(in) :: t, p
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(5), std_dev(5), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(25), out_grad(5)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value, p%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev, p%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(5, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_wilson_ln_k_f32_propagate(value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 5, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_wilson_ln_k_f32_u

  function cubiceos_wilson_pressure_u(comp, t, out, detail, corr) result(stat)
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured), intent(in) :: t
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(4), std_dev(4), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(16), out_grad(4)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_wilson_pressure_propagate(value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_wilson_pressure_u

  function cubiceos_wilson_pressure_f32_u(comp, t, out, detail, corr) result(stat)
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_f32), intent(in) :: t
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(4), std_dev(4), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(16), out_grad(4)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_wilson_pressure_f32_propagate(value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_wilson_pressure_f32_u

  function cubiceos_ln_phi_shift_u(c, t, p, out, detail, corr) result(stat)
    type(rm_cubiceos_measured), intent(in) :: c, t, p
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(3), std_dev(3), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(9), out_grad(3)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [c%value, t%value, p%value]
    std_dev = [c%std_dev, t%std_dev, p%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(3, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_ln_phi_shift_propagate(value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 3, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_ln_phi_shift_u

  function cubiceos_ln_phi_shift_f32_u(c, t, p, out, detail, corr) result(stat)
    type(rm_cubiceos_measured_f32), intent(in) :: c, t, p
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(3), std_dev(3), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(9), out_grad(3)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [c%value, t%value, p%value]
    std_dev = [c%std_dev, t%std_dev, p%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(3, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_ln_phi_shift_f32_propagate(value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 3, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_ln_phi_shift_f32_u

  function cubiceos_z_roots_u(family, a, b, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_measured), intent(in) :: a, b
    type(rm_cubiceos_measured_out), intent(inout) :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(2), std_dev(2), out_value(3), out_std_dev(3)
    real(c_double), target :: flat(4), out_grad(6)
    integer(c_int32_t) :: out_note(3)
    type(c_ptr) :: cptr

    value = [a%value, b%value]
    std_dev = [a%std_dev, b%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 3) return
    call flatten(2, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_z_roots_propagate(family, value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_outs(3, 2, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_z_roots_u

  function cubiceos_z_roots_f32_u(family, a, b, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_measured_f32), intent(in) :: a, b
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(2), std_dev(2), out_value(3), out_std_dev(3)
    real(c_float), target :: flat(4), out_grad(6)
    integer(c_int32_t) :: out_note(3)
    type(c_ptr) :: cptr

    value = [a%value, b%value]
    std_dev = [a%std_dev, b%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 3) return
    call flatten_f32(2, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_z_roots_f32_propagate(family, value, std_dev, cptr, out_value, out_std_dev, &
        out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_outs_f32(3, 2, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_z_roots_f32_u

  function cubiceos_z_phase_u(family, a, b, phase, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family, phase
    type(rm_cubiceos_measured), intent(in) :: a, b
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(2), std_dev(2), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(4), out_grad(2)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [a%value, b%value]
    std_dev = [a%std_dev, b%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(2, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_z_phase_propagate(family, phase, value, std_dev, cptr, out_value, &
        out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 2, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_z_phase_u

  function cubiceos_z_phase_f32_u(family, a, b, phase, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family, phase
    type(rm_cubiceos_measured_f32), intent(in) :: a, b
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(2), std_dev(2), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(4), out_grad(2)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [a%value, b%value]
    std_dev = [a%std_dev, b%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(2, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_z_phase_f32_propagate(family, phase, value, std_dev, cptr, out_value, &
        out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 2, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_z_phase_f32_u

  function cubiceos_alpha_derivs_u(form, f1, f2, f3, tc, t, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: form
    real(c_double), intent(in) :: f1, f2, f3
    type(rm_cubiceos_measured), intent(in) :: tc, t
    type(rm_cubiceos_measured_out), intent(inout) :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(2), std_dev(2), out_value(3), out_std_dev(3)
    real(c_double), target :: flat(4), out_grad(6)
    integer(c_int32_t) :: out_note(3)
    type(c_ptr) :: cptr

    value = [tc%value, t%value]
    std_dev = [tc%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 3) return
    call flatten(2, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_alpha_derivs_propagate(form, f1, f2, f3, value, std_dev, cptr, out_value, &
        out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_outs(3, 2, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_alpha_derivs_u

  function cubiceos_alpha_derivs_f32_u(form, f1, f2, f3, tc, t, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: form
    real(c_float), intent(in) :: f1, f2, f3
    type(rm_cubiceos_measured_f32), intent(in) :: tc, t
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(2), std_dev(2), out_value(3), out_std_dev(3)
    real(c_float), target :: flat(4), out_grad(6)
    integer(c_int32_t) :: out_note(3)
    type(c_ptr) :: cptr

    value = [tc%value, t%value]
    std_dev = [tc%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 3) return
    call flatten_f32(2, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_alpha_derivs_f32_propagate(form, f1, f2, f3, value, std_dev, cptr, &
        out_value, out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_outs_f32(3, 2, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_alpha_derivs_f32_u

  function cubiceos_pure_a_derivs_u(family, form, f1, f2, f3, comp, t, out, detail, &
      corr) result(stat)
    integer(c_int32_t), intent(in) :: family, form
    real(c_double), intent(in) :: f1, f2, f3
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured), intent(in) :: t
    type(rm_cubiceos_measured_out), intent(inout) :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(4), std_dev(4), out_value(3), out_std_dev(3)
    real(c_double), target :: flat(16), out_grad(12)
    integer(c_int32_t) :: out_note(3)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 3) return
    call flatten(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_pure_a_derivs_propagate(family, form, f1, f2, f3, value, std_dev, cptr, &
        out_value, out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_outs(3, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_pure_a_derivs_u

  function cubiceos_pure_a_derivs_f32_u(family, form, f1, f2, f3, comp, t, out, detail, &
      corr) result(stat)
    integer(c_int32_t), intent(in) :: family, form
    real(c_float), intent(in) :: f1, f2, f3
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_f32), intent(in) :: t
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(4), std_dev(4), out_value(3), out_std_dev(3)
    real(c_float), target :: flat(16), out_grad(12)
    integer(c_int32_t) :: out_note(3)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 3) return
    call flatten_f32(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_pure_a_derivs_f32_propagate(family, form, f1, f2, f3, value, std_dev, cptr, &
        out_value, out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_outs_f32(3, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_pure_a_derivs_f32_u

  function cubiceos_pressure_alpha_u(family, form, f1, f2, f3, comp, t, v, out, detail, &
      corr) result(stat)
    integer(c_int32_t), intent(in) :: family, form
    real(c_double), intent(in) :: f1, f2, f3
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured), intent(in) :: t, v
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(5), std_dev(5), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(25), out_grad(5)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value, v%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev, v%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(5, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_pressure_alpha_propagate(family, form, f1, f2, f3, value, std_dev, cptr, &
        out_value, out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 5, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_pressure_alpha_u

  function cubiceos_pressure_alpha_f32_u(family, form, f1, f2, f3, comp, t, v, out, detail, &
      corr) result(stat)
    integer(c_int32_t), intent(in) :: family, form
    real(c_float), intent(in) :: f1, f2, f3
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_f32), intent(in) :: t, v
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(5), std_dev(5), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(25), out_grad(5)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value, v%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev, v%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(5, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_pressure_alpha_f32_propagate(family, form, f1, f2, f3, value, std_dev, &
        cptr, out_value, out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 5, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_pressure_alpha_f32_u

  function cubiceos_z_alpha_u(family, form, f1, f2, f3, comp, t, p, phase, out, detail, &
      corr) result(stat)
    integer(c_int32_t), intent(in) :: family, form, phase
    real(c_double), intent(in) :: f1, f2, f3
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured), intent(in) :: t, p
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(5), std_dev(5), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(25), out_grad(5)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value, p%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev, p%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(5, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_z_alpha_propagate(family, form, f1, f2, f3, phase, value, std_dev, cptr, &
        out_value, out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 5, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_z_alpha_u

  function cubiceos_z_alpha_f32_u(family, form, f1, f2, f3, comp, t, p, phase, out, detail, &
      corr) result(stat)
    integer(c_int32_t), intent(in) :: family, form, phase
    real(c_float), intent(in) :: f1, f2, f3
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_f32), intent(in) :: t, p
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(5), std_dev(5), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(25), out_grad(5)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value, p%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev, p%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(5, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_z_alpha_f32_propagate(family, form, f1, f2, f3, phase, value, std_dev, &
        cptr, out_value, out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 5, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_z_alpha_f32_u

  function cubiceos_ln_phi_alpha_u(family, form, f1, f2, f3, comp, t, p, phase, out, detail, &
      corr) result(stat)
    integer(c_int32_t), intent(in) :: family, form, phase
    real(c_double), intent(in) :: f1, f2, f3
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured), intent(in) :: t, p
    type(rm_cubiceos_measured_out), intent(inout) :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(5), std_dev(5), out_value(2), out_std_dev(2)
    real(c_double), target :: flat(25), out_grad(10)
    integer(c_int32_t) :: out_note(2)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value, p%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev, p%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 2) return
    call flatten(5, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_ln_phi_alpha_propagate(family, form, f1, f2, f3, phase, value, std_dev, &
        cptr, out_value, out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_outs(2, 5, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_ln_phi_alpha_u

  function cubiceos_ln_phi_alpha_f32_u(family, form, f1, f2, f3, comp, t, p, phase, out, detail, &
      corr) result(stat)
    integer(c_int32_t), intent(in) :: family, form, phase
    real(c_float), intent(in) :: f1, f2, f3
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_f32), intent(in) :: t, p
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(5), std_dev(5), out_value(2), out_std_dev(2)
    real(c_float), target :: flat(25), out_grad(10)
    integer(c_int32_t) :: out_note(2)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value, p%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev, p%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 2) return
    call flatten_f32(5, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_ln_phi_alpha_f32_propagate(family, form, f1, f2, f3, phase, value, std_dev, &
        cptr, out_value, out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_outs_f32(2, 5, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_ln_phi_alpha_f32_u

  function cubiceos_saturation_pressure_u(family, comp, t, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured), intent(in) :: t
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(4), std_dev(4), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(16), out_grad(4)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_saturation_pressure_propagate(family, value, std_dev, cptr, out_value, &
        out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_saturation_pressure_u

  function cubiceos_saturation_pressure_f32_u(family, comp, t, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_f32), intent(in) :: t
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(4), std_dev(4), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(16), out_grad(4)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_saturation_pressure_f32_propagate(family, value, std_dev, cptr, out_value, &
        out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_saturation_pressure_f32_u

  function cubiceos_saturation_z_u(family, comp, t, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured), intent(in) :: t
    type(rm_cubiceos_measured_out), intent(inout) :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(4), std_dev(4), out_value(2), out_std_dev(2)
    real(c_double), target :: flat(16), out_grad(8)
    integer(c_int32_t) :: out_note(2)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 2) return
    call flatten(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_saturation_z_propagate(family, value, std_dev, cptr, out_value, &
        out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_outs(2, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_saturation_z_u

  function cubiceos_saturation_z_f32_u(family, comp, t, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_f32), intent(in) :: t
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(4), std_dev(4), out_value(2), out_std_dev(2)
    real(c_float), target :: flat(16), out_grad(8)
    integer(c_int32_t) :: out_note(2)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, t%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, t%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    if (size(out) < 2) return
    call flatten_f32(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_saturation_z_f32_propagate(family, value, std_dev, cptr, out_value, &
        out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_outs_f32(2, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_saturation_z_f32_u

  function cubiceos_saturation_temperature_u(family, comp, p, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_u), intent(in) :: comp
    type(rm_cubiceos_measured), intent(in) :: p
    type(rm_cubiceos_measured_out), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_double) :: value(4), std_dev(4), out_value(1), out_std_dev(1)
    real(c_double), target :: flat(16), out_grad(4)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, p%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, p%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_saturation_temperature_propagate(family, value, std_dev, cptr, out_value, &
        out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out(1, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_saturation_temperature_u

  function cubiceos_saturation_temperature_f32_u(family, comp, p, out, detail, corr) result(stat)
    integer(c_int32_t), intent(in) :: family
    type(rm_cubiceos_component_f32_u), intent(in) :: comp
    type(rm_cubiceos_measured_f32), intent(in) :: p
    type(rm_cubiceos_measured_out_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    real(c_float), intent(in), optional :: corr(:, :)
    integer(c_int32_t) :: stat
    real(c_float) :: value(4), std_dev(4), out_value(1), out_std_dev(1)
    real(c_float), target :: flat(16), out_grad(4)
    integer(c_int32_t) :: out_note(1)
    type(c_ptr) :: cptr

    value = [comp%tc%value, comp%pc%value, comp%omega%value, p%value]
    std_dev = [comp%tc%std_dev, comp%pc%std_dev, comp%omega%std_dev, p%std_dev]
    stat = CUBICEOS_INVALID_INPUT
    call flatten_f32(4, corr, flat, cptr)
    if (.not. c_associated(cptr) .and. present(corr)) return
    stat = c_cubiceos_saturation_temperature_f32_propagate(family, value, std_dev, cptr, &
        out_value, out_std_dev, out_grad, out_note, detail)
    if (stat == CUBICEOS_OK) call fill_out_f32(1, 4, out_value, out_std_dev, out_grad, out_note, out)
  end function cubiceos_saturation_temperature_f32_u

! END GENERATED UNCERTAIN PROCEDURES

  function cubiceos_ph_flash(mixture, z, coefficients, reference, p, target, t_min, t_max, x, y, t_out, out, detail) &
      result(stat)
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: z(:), coefficients(:), reference(:)
    real(c_double), intent(in) :: p, target, t_min, t_max
    real(c_double), intent(inout), contiguous :: x(:), y(:)
    real(c_double), intent(inout) :: t_out
    type(rm_cubiceos_flash), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_ph_flash(mixture, z, int(size(z), c_size_t), coefficients, int(size(coefficients), c_size_t), &
        reference, int(size(reference), c_size_t), p, target, t_min, t_max, x, y, &
        int(min(size(x), size(y)), c_size_t), t_out, out, detail)
  end function cubiceos_ph_flash

  function cubiceos_ps_flash(mixture, z, coefficients, reference, p, target, t_min, t_max, x, y, t_out, out, detail) &
      result(stat)
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: z(:), coefficients(:), reference(:)
    real(c_double), intent(in) :: p, target, t_min, t_max
    real(c_double), intent(inout), contiguous :: x(:), y(:)
    real(c_double), intent(inout) :: t_out
    type(rm_cubiceos_flash), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_ps_flash(mixture, z, int(size(z), c_size_t), coefficients, int(size(coefficients), c_size_t), &
        reference, int(size(reference), c_size_t), p, target, t_min, t_max, x, y, &
        int(min(size(x), size(y)), c_size_t), t_out, out, detail)
  end function cubiceos_ps_flash

  !> out(1:3) receives temperature (K), pressure (Pa) and molar volume (m^3/mol).
  function cubiceos_critical_point(mixture, z, out, detail) result(stat)
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    if (size(out) < 3) then
      stat = c_cubiceos_critical_point(mixture, z, 0_c_size_t, out, detail)
    else
      stat = c_cubiceos_critical_point(mixture, z, int(size(z), c_size_t), out, detail)
    end if
  end function cubiceos_critical_point

  function cubiceos_critical_point_from(mixture, z, t_guess, v_guess, out, detail) result(stat)
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(in) :: t_guess, v_guess
    real(c_double), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_critical_point_from(mixture, z, int(size(z), c_size_t), t_guess, v_guess, out, detail)
  end function cubiceos_critical_point_from

  function cubiceos_phase_envelope(mixture, z, t, points, incipient, sizes, detail) result(stat)
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(inout), contiguous :: points(:), incipient(:)
    integer(c_size_t), intent(inout) :: sizes(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    if (size(sizes) < 3) then
      stat = c_cubiceos_phase_envelope(mixture, z, 0_c_size_t, t, points, 0_c_size_t, incipient, 0_c_size_t, sizes, detail)
    else
      stat = c_cubiceos_phase_envelope(mixture, z, int(size(z), c_size_t), t, points, int(size(points), c_size_t), &
          incipient, int(size(incipient), c_size_t), sizes, detail)
    end if
  end function cubiceos_phase_envelope

  function cubiceos_phase_envelope_with_options(mixture, z, t, branch, step, npoints, points, &
      incipient, sizes, detail) result(stat)
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(in) :: t
    integer(c_int32_t), intent(in) :: branch
    real(c_double), intent(in) :: step
    integer(c_size_t), intent(in) :: npoints
    real(c_double), intent(inout), contiguous :: points(:), incipient(:)
    integer(c_size_t), intent(inout) :: sizes(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    if (size(sizes) < 3) then
      stat = c_cubiceos_phase_envelope_with_options(mixture, z, 0_c_size_t, t, branch, step, &
          npoints, points, 0_c_size_t, incipient, 0_c_size_t, sizes, detail)
    else
      stat = c_cubiceos_phase_envelope_with_options(mixture, z, int(size(z), c_size_t), t, branch, &
          step, npoints, points, int(size(points), c_size_t),  &
          incipient, int(size(incipient), c_size_t), sizes, detail)
    end if
  end function cubiceos_phase_envelope_with_options

  function cubiceos_full_phase_envelope(mixture, z, t, step, npoints, points, incipient, sizes, values, detail) result(stat)
    type(rm_cubiceos_mixture), intent(in) :: mixture
    real(c_double), intent(in), contiguous :: z(:)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: step
    integer(c_size_t), intent(in) :: npoints
    real(c_double), intent(inout), contiguous :: points(:), incipient(:), values(:)
    integer(c_size_t), intent(inout) :: sizes(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    if (size(sizes) < 2 .or. size(values) < 11) then
      stat = c_cubiceos_full_phase_envelope(mixture, z, 0_c_size_t, t, step, npoints, points, &
          0_c_size_t, incipient, 0_c_size_t, sizes, values, detail)
    else
      stat = c_cubiceos_full_phase_envelope(mixture, z, int(size(z), c_size_t), t, step, npoints, &
          points, int(size(points), c_size_t),  &
          incipient, int(size(incipient), c_size_t), sizes, values, detail)
    end if
  end function cubiceos_full_phase_envelope

  function cubiceos_ph_flash_f32(mixture, z, coefficients, reference, p, target, t_min, t_max, x, y, t_out, out, detail) &
      result(stat)
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: z(:), coefficients(:), reference(:)
    real(c_float), intent(in) :: p, target, t_min, t_max
    real(c_float), intent(inout), contiguous :: x(:), y(:)
    real(c_float), intent(inout) :: t_out
    type(rm_cubiceos_flash_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_ph_flash_f32(mixture, z, int(size(z), c_size_t), coefficients, int(size(coefficients), c_size_t), &
        reference, int(size(reference), c_size_t), p, target, t_min, t_max, x, y, &
        int(min(size(x), size(y)), c_size_t), t_out, out, detail)
  end function cubiceos_ph_flash_f32

  function cubiceos_ps_flash_f32(mixture, z, coefficients, reference, p, target, t_min, t_max, x, y, t_out, out, detail) &
      result(stat)
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: z(:), coefficients(:), reference(:)
    real(c_float), intent(in) :: p, target, t_min, t_max
    real(c_float), intent(inout), contiguous :: x(:), y(:)
    real(c_float), intent(inout) :: t_out
    type(rm_cubiceos_flash_f32), intent(inout) :: out
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_ps_flash_f32(mixture, z, int(size(z), c_size_t), coefficients, int(size(coefficients), c_size_t), &
        reference, int(size(reference), c_size_t), p, target, t_min, t_max, x, y, &
        int(min(size(x), size(y)), c_size_t), t_out, out, detail)
  end function cubiceos_ps_flash_f32

  !> out(1:3) receives temperature (K), pressure (Pa) and molar volume (m^3/mol).
  function cubiceos_critical_point_f32(mixture, z, out, detail) result(stat)
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    if (size(out) < 3) then
      stat = c_cubiceos_critical_point_f32(mixture, z, 0_c_size_t, out, detail)
    else
      stat = c_cubiceos_critical_point_f32(mixture, z, int(size(z), c_size_t), out, detail)
    end if
  end function cubiceos_critical_point_f32

  function cubiceos_critical_point_from_f32(mixture, z, t_guess, v_guess, out, detail) result(stat)
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(in) :: t_guess, v_guess
    real(c_float), intent(inout), contiguous :: out(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    stat = c_cubiceos_critical_point_from_f32(mixture, z, int(size(z), c_size_t), t_guess, v_guess, out, detail)
  end function cubiceos_critical_point_from_f32

  function cubiceos_phase_envelope_f32(mixture, z, t, points, incipient, sizes, detail) result(stat)
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(inout), contiguous :: points(:), incipient(:)
    integer(c_size_t), intent(inout) :: sizes(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    if (size(sizes) < 3) then
      stat = c_cubiceos_phase_envelope_f32(mixture, z, 0_c_size_t, t, points, 0_c_size_t, &
          incipient, 0_c_size_t, sizes, detail)
    else
      stat = c_cubiceos_phase_envelope_f32(mixture, z, int(size(z), c_size_t), t, points, int(size(points), c_size_t), &
          incipient, int(size(incipient), c_size_t), sizes, detail)
    end if
  end function cubiceos_phase_envelope_f32

  function cubiceos_phase_envelope_with_options_f32(mixture, z, t, branch, step, npoints, points, &
      incipient, sizes, detail) result(stat)
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(in) :: t
    integer(c_int32_t), intent(in) :: branch
    real(c_float), intent(in) :: step
    integer(c_size_t), intent(in) :: npoints
    real(c_float), intent(inout), contiguous :: points(:), incipient(:)
    integer(c_size_t), intent(inout) :: sizes(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    if (size(sizes) < 3) then
      stat = c_cubiceos_phase_envelope_with_options_f32(mixture, z, 0_c_size_t, t, branch, step, &
          npoints, points, 0_c_size_t, incipient, 0_c_size_t, sizes, detail)
    else
      stat = c_cubiceos_phase_envelope_with_options_f32(mixture, z, int(size(z), c_size_t), t, &
          branch, step, npoints, points, int(size(points), c_size_t),  &
          incipient, int(size(incipient), c_size_t), sizes, detail)
    end if
  end function cubiceos_phase_envelope_with_options_f32

  function cubiceos_full_phase_envelope_f32(mixture, z, t, step, npoints, points, incipient, sizes, &
      values, detail) result(stat)
    type(rm_cubiceos_mixture_f32), intent(in) :: mixture
    real(c_float), intent(in), contiguous :: z(:)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: step
    integer(c_size_t), intent(in) :: npoints
    real(c_float), intent(inout), contiguous :: points(:), incipient(:), values(:)
    integer(c_size_t), intent(inout) :: sizes(:)
    type(rm_cubiceos_error_detail), intent(inout), optional :: detail
    integer(c_int32_t) :: stat
    if (size(sizes) < 2 .or. size(values) < 11) then
      stat = c_cubiceos_full_phase_envelope_f32(mixture, z, 0_c_size_t, t, step, npoints, points, &
          0_c_size_t, incipient, 0_c_size_t, sizes, values, detail)
    else
      stat = c_cubiceos_full_phase_envelope_f32(mixture, z, int(size(z), c_size_t), t, step, &
          npoints, points, int(size(points), c_size_t),  &
          incipient, int(size(incipient), c_size_t), sizes, values, detail)
    end if
  end function cubiceos_full_phase_envelope_f32

end module ricemath_cubiceos
