!> Replays every row of the results file of wasm/examples/fixture_results.rs (the rows of
!> tests/fixtures) through the Fortran module and compares status, error name and result bits.
!> The file is named by the environment variable RICEMATH_CUBIC_EOS_RESULTS.
module replay_cases
  use, intrinsic :: iso_c_binding
  use ricemath_cubiceos
  implicit none

  integer, parameter :: MAX_VALUES = 8192, N_FUNCTIONS = 37
  real(c_double) :: args(MAX_VALUES), got(MAX_VALUES)
  integer :: n_args = 0, position = 0, n_got = 0

contains

  function take() result(value)
    real(c_double) :: value

    position = position + 1
    if (position > n_args) error stop "replay: too few values"
    value = args(position)
  end function take

  function take_int() result(value)
    integer :: value

    value = int(take())
  end function take_int

  subroutine put(values)
    real(c_double), intent(in) :: values(:)

    got(n_got + 1:n_got + size(values)) = values
    n_got = n_got + size(values)
  end subroutine put

  subroutine call_function(number, double, stat, detail)
    integer, intent(in) :: number
    logical, intent(in) :: double
    integer(c_int32_t), intent(out) :: stat
    type(rm_cubiceos_error_detail), intent(inout) :: detail
    integer, parameter :: MC = 66, MK = MC * MC
    integer :: n, m, i
    integer(c_int32_t) :: code, code2
    real(c_float) :: r1_f32, r2_f32, r3_f32
    real(c_double) :: r1, r2, r3, s1, v1(MC), v2(MC), w1(MC), w2(MC), w3(MC), work(3 * MC)
    real(c_float) :: s1_f32, v1_f32(MC), v2_f32(MC), w1_f32(MC), w2_f32(MC), w3_f32(MC)
    real(c_float) :: work_f32(3 * MC)
    real(c_double), allocatable :: kij(:)
    real(c_float), allocatable :: kij_f32(:)
    type(rm_cubiceos_component) :: comp, comps(MC)
    type(rm_cubiceos_component_f32) :: comp_f32, comps_f32(MC)
    type(rm_cubiceos_mixture) :: mixture
    type(rm_cubiceos_mixture_f32) :: mixture_f32
    type(rm_cubiceos_mix_params) :: params
    type(rm_cubiceos_mix_params_f32) :: params_f32
    type(rm_cubiceos_roots) :: roots
    type(rm_cubiceos_roots_f32) :: roots_f32
    type(rm_cubiceos_flash) :: flash
    type(rm_cubiceos_flash_f32) :: flash_f32
    target :: comps, comps_f32, kij, kij_f32

    allocate (kij(MK), kij_f32(MK))
    stat = -1
    select case (number)
    case (0)
      if (double) then
        code = int(take_int(), c_int32_t)
        s1 = 0
        stat = cubiceos_omega_a(code, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        s1_f32 = 0
        stat = cubiceos_omega_a_f32(code, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (1)
      if (double) then
        code = int(take_int(), c_int32_t)
        s1 = 0
        stat = cubiceos_omega_b(code, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        s1_f32 = 0
        stat = cubiceos_omega_b_f32(code, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (2)
      if (double) then
        code = int(take_int(), c_int32_t)
        r1 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_m_factor(code, r1, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        r1_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_m_factor_f32(code, r1_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (3)
      if (double) then
        code = int(take_int(), c_int32_t)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_alpha(code, r1, r2, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_alpha_f32(code, r1_f32, r2_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (4)
      if (double) then
        code = int(take_int(), c_int32_t)
        comp%tc = real(take(), c_double); comp%pc = real(take(), c_double); comp%omega = &
            real(take(), c_double)
        r1 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_pure_a(code, comp, r1, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        comp_f32%tc = real(take(), c_float); comp_f32%pc = real(take(), c_float); comp_f32%omega = &
            real(take(), c_float)
        r1_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_pure_a_f32(code, comp_f32, r1_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (5)
      if (double) then
        code = int(take_int(), c_int32_t)
        comp%tc = real(take(), c_double); comp%pc = real(take(), c_double); comp%omega = &
            real(take(), c_double)
        r1 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_pure_da_dt(code, comp, r1, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        comp_f32%tc = real(take(), c_float); comp_f32%pc = real(take(), c_float); comp_f32%omega = &
            real(take(), c_float)
        r1_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_pure_da_dt_f32(code, comp_f32, r1_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (6)
      if (double) then
        code = int(take_int(), c_int32_t)
        comp%tc = real(take(), c_double); comp%pc = real(take(), c_double); comp%omega = &
            real(take(), c_double)
        s1 = 0
        stat = cubiceos_pure_b(code, comp, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        comp_f32%tc = real(take(), c_float); comp_f32%pc = real(take(), c_float); comp_f32%omega = &
            real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_pure_b_f32(code, comp_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (7)
      if (double) then
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps(n)
        m = take_int(); call take_kij(m)
        mixture = cubiceos_mixture_of(comps(1:n), code, kij(1:m))
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        params = rm_cubiceos_mix_params(0, 0, 0)
        stat = cubiceos_mixture_params(mixture, v1(1:n), r1, work(1:3*n), params, detail)
        if (stat == 0) then
          call put([real(params%a, c_double), real(params%b, c_double), real(params%da_dt, &
              c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps_f32(n)
        m = take_int(); call take_kij_f32(m)
        mixture_f32 = cubiceos_mixture_of_f32(comps_f32(1:n), code, kij_f32(1:m))
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        params_f32 = rm_cubiceos_mix_params_f32(0, 0, 0)
        stat = cubiceos_mixture_params_f32(mixture_f32, v1_f32(1:n), r1_f32, work_f32(1:3*n), &
            params_f32, detail)
        if (stat == 0) then
          call put([real(params_f32%a, c_double), real(params_f32%b, c_double), &
              real(params_f32%da_dt, c_double)])
        end if
      end if
    case (8)
      if (double) then
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps(n)
        m = take_int(); call take_kij(m)
        mixture = cubiceos_mixture_of(comps(1:n), code, kij(1:m))
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_mixture_d2a_dt2(mixture, v1(1:n), r1, work(1:3*n), s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps_f32(n)
        m = take_int(); call take_kij_f32(m)
        mixture_f32 = cubiceos_mixture_of_f32(comps_f32(1:n), code, kij_f32(1:m))
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_mixture_d2a_dt2_f32(mixture_f32, v1_f32(1:n), r1_f32, work_f32(1:3*n), &
            s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (9)
      if (double) then
        n = take_int()
        call take_vector(v1, n)
        call take_vector(v2, n)
        s1 = 0
        stat = cubiceos_rachford_rice(v1(1:n), v2(1:n), s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        n = take_int()
        call take_vector_f32(v1_f32, n)
        call take_vector_f32(v2_f32, n)
        s1_f32 = 0
        stat = cubiceos_rachford_rice_f32(v1_f32(1:n), v2_f32(1:n), s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (10)
      if (double) then
        n = take_int()
        call take_vector(v1, n)
        call take_vector(v2, n)
        r1 = real(take(), c_double)
        w1 = 0
        w2 = 0
        s1 = 0
        stat = cubiceos_phase_compositions(v1(1:n), v2(1:n), r1, w1(1:n), w2(1:n), detail)
        if (stat == 0) then
          call put(real(w1(1:n), c_double))
          call put(real(w2(1:n), c_double))
        end if
      else
        n = take_int()
        call take_vector_f32(v1_f32, n)
        call take_vector_f32(v2_f32, n)
        r1_f32 = real(take(), c_float)
        w1_f32 = 0
        w2_f32 = 0
        s1_f32 = 0
        stat = cubiceos_phase_compositions_f32(v1_f32(1:n), v2_f32(1:n), r1_f32, w1_f32(1:n), &
            w2_f32(1:n), detail)
        if (stat == 0) then
          call put(real(w1_f32(1:n), c_double))
          call put(real(w2_f32(1:n), c_double))
        end if
      end if
    case (11)
      if (double) then
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps(n)
        m = take_int(); call take_kij(m)
        mixture = cubiceos_mixture_of(comps(1:n), code, kij(1:m))
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        r3 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_residual_enthalpy(mixture, v1(1:n), r1, r2, r3, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps_f32(n)
        m = take_int(); call take_kij_f32(m)
        mixture_f32 = cubiceos_mixture_of_f32(comps_f32(1:n), code, kij_f32(1:m))
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        r3_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_residual_enthalpy_f32(mixture_f32, v1_f32(1:n), r1_f32, r2_f32, r3_f32, &
            s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (12)
      if (double) then
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps(n)
        m = take_int(); call take_kij(m)
        mixture = cubiceos_mixture_of(comps(1:n), code, kij(1:m))
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        r3 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_residual_entropy(mixture, v1(1:n), r1, r2, r3, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps_f32(n)
        m = take_int(); call take_kij_f32(m)
        mixture_f32 = cubiceos_mixture_of_f32(comps_f32(1:n), code, kij_f32(1:m))
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        r3_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_residual_entropy_f32(mixture_f32, v1_f32(1:n), r1_f32, r2_f32, r3_f32, &
            s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (13)
      if (double) then
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps(n)
        m = take_int(); call take_kij(m)
        mixture = cubiceos_mixture_of(comps(1:n), code, kij(1:m))
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        r3 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_residual_gibbs(mixture, v1(1:n), r1, r2, r3, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps_f32(n)
        m = take_int(); call take_kij_f32(m)
        mixture_f32 = cubiceos_mixture_of_f32(comps_f32(1:n), code, kij_f32(1:m))
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        r3_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_residual_gibbs_f32(mixture_f32, v1_f32(1:n), r1_f32, r2_f32, r3_f32, s1_f32, &
            detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (14)
      if (double) then
        code = int(take_int(), c_int32_t)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        roots%count = 0; roots%z = 0
        stat = cubiceos_z_roots(code, r1, r2, roots, detail)
        if (stat == 0) then
          call put([real(roots%count, c_double), real(roots%z, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        roots_f32%count = 0; roots_f32%z = 0
        stat = cubiceos_z_roots_f32(code, r1_f32, r2_f32, roots_f32, detail)
        if (stat == 0) then
          call put([real(roots_f32%count, c_double), real(roots_f32%z, c_double)])
        end if
      end if
    case (15)
      if (double) then
        code = int(take_int(), c_int32_t)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        code2 = int(take_int(), c_int32_t)
        s1 = 0
        stat = cubiceos_z_phase(code, r1, r2, code2, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        code2 = int(take_int(), c_int32_t)
        s1_f32 = 0
        stat = cubiceos_z_phase_f32(code, r1_f32, r2_f32, code2, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (16)
      if (double) then
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps(n)
        m = take_int(); call take_kij(m)
        mixture = cubiceos_mixture_of(comps(1:n), code, kij(1:m))
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_pressure(mixture, v1(1:n), r1, r2, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps_f32(n)
        m = take_int(); call take_kij_f32(m)
        mixture_f32 = cubiceos_mixture_of_f32(comps_f32(1:n), code, kij_f32(1:m))
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_pressure_f32(mixture_f32, v1_f32(1:n), r1_f32, r2_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (17)
      if (double) then
        n = take_int()
        call take_vector(v1, n)
        call take_vector(v2, n)
        r1 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_translated_volume(v1(1:n), v2(1:n), r1, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        n = take_int()
        call take_vector_f32(v1_f32, n)
        call take_vector_f32(v2_f32, n)
        r1_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_translated_volume_f32(v1_f32(1:n), v2_f32(1:n), r1_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (18)
      if (double) then
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        r3 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_ln_phi_shift(r1, r2, r3, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        r3_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_ln_phi_shift_f32(r1_f32, r2_f32, r3_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (19)
      if (double) then
        comp%tc = real(take(), c_double); comp%pc = real(take(), c_double); comp%omega = &
            real(take(), c_double)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_wilson_k(comp, r1, r2, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        comp_f32%tc = real(take(), c_float); comp_f32%pc = real(take(), c_float); comp_f32%omega = &
            real(take(), c_float)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_wilson_k_f32(comp_f32, r1_f32, r2_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (20)
      if (double) then
        comp%tc = real(take(), c_double); comp%pc = real(take(), c_double); comp%omega = &
            real(take(), c_double)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_wilson_ln_k(comp, r1, r2, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        comp_f32%tc = real(take(), c_float); comp_f32%pc = real(take(), c_float); comp_f32%omega = &
            real(take(), c_float)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_wilson_ln_k_f32(comp_f32, r1_f32, r2_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (21)
      if (double) then
        comp%tc = real(take(), c_double); comp%pc = real(take(), c_double); comp%omega = &
            real(take(), c_double)
        r1 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_wilson_pressure(comp, r1, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        comp_f32%tc = real(take(), c_float); comp_f32%pc = real(take(), c_float); comp_f32%omega = &
            real(take(), c_float)
        r1_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_wilson_pressure_f32(comp_f32, r1_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (22)
      if (double) then
        n = take_int(); call take_comps(n)
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_wilson_bubble_pressure(comps(1:n), v1(1:n), r1, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        n = take_int(); call take_comps_f32(n)
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_wilson_bubble_pressure_f32(comps_f32(1:n), v1_f32(1:n), r1_f32, s1_f32, &
            detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (23)
      if (double) then
        n = take_int(); call take_comps(n)
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_wilson_dew_pressure(comps(1:n), v1(1:n), r1, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        n = take_int(); call take_comps_f32(n)
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_wilson_dew_pressure_f32(comps_f32(1:n), v1_f32(1:n), r1_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (24)
      if (double) then
        n = take_int(); call take_comps(n)
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_wilson_bubble_temperature(comps(1:n), v1(1:n), r1, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        n = take_int(); call take_comps_f32(n)
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_wilson_bubble_temperature_f32(comps_f32(1:n), v1_f32(1:n), r1_f32, s1_f32, &
            detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (25)
      if (double) then
        n = take_int(); call take_comps(n)
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_wilson_dew_temperature(comps(1:n), v1(1:n), r1, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        n = take_int(); call take_comps_f32(n)
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_wilson_dew_temperature_f32(comps_f32(1:n), v1_f32(1:n), r1_f32, s1_f32, &
            detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (26)
      if (double) then
        n = take_int(); call take_comps(n)
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        w1 = 0
        s1 = 0
        stat = cubiceos_wilson_vapor_fraction(comps(1:n), v1(1:n), r1, r2, w1(1:n), s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        n = take_int(); call take_comps_f32(n)
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        w1_f32 = 0
        s1_f32 = 0
        stat = cubiceos_wilson_vapor_fraction_f32(comps_f32(1:n), v1_f32(1:n), r1_f32, r2_f32, &
            w1_f32(1:n), s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (27)
      if (double) then
        n = take_int(); call take_comps(n)
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        w1 = 0
        w2 = 0
        w3 = 0
        s1 = 0
        stat = cubiceos_wilson_flash(comps(1:n), v1(1:n), r1, r2, w1(1:n), w2(1:n), w3(1:n), s1, &
            detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
          call put(real(w2(1:n), c_double))
          call put(real(w3(1:n), c_double))
        end if
      else
        n = take_int(); call take_comps_f32(n)
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        w1_f32 = 0
        w2_f32 = 0
        w3_f32 = 0
        s1_f32 = 0
        stat = cubiceos_wilson_flash_f32(comps_f32(1:n), v1_f32(1:n), r1_f32, r2_f32, w1_f32(1:n), &
            w2_f32(1:n), w3_f32(1:n), s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
          call put(real(w2_f32(1:n), c_double))
          call put(real(w3_f32(1:n), c_double))
        end if
      end if
    case (28)
      if (double) then
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps(n)
        m = take_int(); call take_kij(m)
        mixture = cubiceos_mixture_of(comps(1:n), code, kij(1:m))
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        r3 = real(take(), c_double)
        w1 = 0
        s1 = 0
        stat = cubiceos_ln_phi(mixture, v1(1:n), r1, r2, r3, w1(1:n), detail)
        if (stat == 0) then
          call put(real(w1(1:n), c_double))
        end if
      else
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps_f32(n)
        m = take_int(); call take_kij_f32(m)
        mixture_f32 = cubiceos_mixture_of_f32(comps_f32(1:n), code, kij_f32(1:m))
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        r3_f32 = real(take(), c_float)
        w1_f32 = 0
        s1_f32 = 0
        stat = cubiceos_ln_phi_f32(mixture_f32, v1_f32(1:n), r1_f32, r2_f32, r3_f32, w1_f32(1:n), &
            detail)
        if (stat == 0) then
          call put(real(w1_f32(1:n), c_double))
        end if
      end if
    case (29)
      if (double) then
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps(n)
        m = take_int(); call take_kij(m)
        mixture = cubiceos_mixture_of(comps(1:n), code, kij(1:m))
        call take_vector(v1, n)
        call take_vector(v2, n)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_tangent_plane_distance(mixture, v1(1:n), v2(1:n), r1, r2, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps_f32(n)
        m = take_int(); call take_kij_f32(m)
        mixture_f32 = cubiceos_mixture_of_f32(comps_f32(1:n), code, kij_f32(1:m))
        call take_vector_f32(v1_f32, n)
        call take_vector_f32(v2_f32, n)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_tangent_plane_distance_f32(mixture_f32, v1_f32(1:n), v2_f32(1:n), r1_f32, &
            r2_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (30)
      if (double) then
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps(n)
        m = take_int(); call take_kij(m)
        mixture = cubiceos_mixture_of(comps(1:n), code, kij(1:m))
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        w1 = 0
        s1 = 0
        stat = cubiceos_stability_test(mixture, v1(1:n), r1, r2, w1(1:n), s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
          call put(real(w1(1:n), c_double))
        end if
      else
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps_f32(n)
        m = take_int(); call take_kij_f32(m)
        mixture_f32 = cubiceos_mixture_of_f32(comps_f32(1:n), code, kij_f32(1:m))
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        w1_f32 = 0
        s1_f32 = 0
        stat = cubiceos_stability_test_f32(mixture_f32, v1_f32(1:n), r1_f32, r2_f32, w1_f32(1:n), &
            s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
          call put(real(w1_f32(1:n), c_double))
        end if
      end if
    case (31)
      if (double) then
        code = int(take_int(), c_int32_t)
        comp%tc = real(take(), c_double); comp%pc = real(take(), c_double); comp%omega = &
            real(take(), c_double)
        r1 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_saturation_pressure(code, comp, r1, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        comp_f32%tc = real(take(), c_float); comp_f32%pc = real(take(), c_float); comp_f32%omega = &
            real(take(), c_float)
        r1_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_saturation_pressure_f32(code, comp_f32, r1_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (32)
      if (double) then
        code = int(take_int(), c_int32_t)
        comp%tc = real(take(), c_double); comp%pc = real(take(), c_double); comp%omega = &
            real(take(), c_double)
        r1 = real(take(), c_double)
        w1 = 0
        stat = cubiceos_saturation_z(code, comp, r1, w1(1:2), detail)
        if (stat == 0) then
          call put(real(w1(1:2), c_double))
        end if
      else
        code = int(take_int(), c_int32_t)
        comp_f32%tc = real(take(), c_float); comp_f32%pc = real(take(), c_float); comp_f32%omega = &
            real(take(), c_float)
        r1_f32 = real(take(), c_float)
        w1_f32 = 0
        stat = cubiceos_saturation_z_f32(code, comp_f32, r1_f32, w1_f32(1:2), detail)
        if (stat == 0) then
          call put(real(w1_f32(1:2), c_double))
        end if
      end if
    case (33)
      if (double) then
        code = int(take_int(), c_int32_t)
        comp%tc = real(take(), c_double); comp%pc = real(take(), c_double); comp%omega = &
            real(take(), c_double)
        r1 = real(take(), c_double)
        s1 = 0
        stat = cubiceos_saturation_temperature(code, comp, r1, s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
        end if
      else
        code = int(take_int(), c_int32_t)
        comp_f32%tc = real(take(), c_float); comp_f32%pc = real(take(), c_float); comp_f32%omega = &
            real(take(), c_float)
        r1_f32 = real(take(), c_float)
        s1_f32 = 0
        stat = cubiceos_saturation_temperature_f32(code, comp_f32, r1_f32, s1_f32, detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
        end if
      end if
    case (34)
      if (double) then
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps(n)
        m = take_int(); call take_kij(m)
        mixture = cubiceos_mixture_of(comps(1:n), code, kij(1:m))
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        w1 = 0
        s1 = 0
        stat = cubiceos_bubble_pressure(mixture, v1(1:n), r1, w1(1:n), s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
          call put(real(w1(1:n), c_double))
        end if
      else
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps_f32(n)
        m = take_int(); call take_kij_f32(m)
        mixture_f32 = cubiceos_mixture_of_f32(comps_f32(1:n), code, kij_f32(1:m))
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        w1_f32 = 0
        s1_f32 = 0
        stat = cubiceos_bubble_pressure_f32(mixture_f32, v1_f32(1:n), r1_f32, w1_f32(1:n), s1_f32, &
            detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
          call put(real(w1_f32(1:n), c_double))
        end if
      end if
    case (35)
      if (double) then
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps(n)
        m = take_int(); call take_kij(m)
        mixture = cubiceos_mixture_of(comps(1:n), code, kij(1:m))
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        w1 = 0
        s1 = 0
        stat = cubiceos_dew_pressure(mixture, v1(1:n), r1, w1(1:n), s1, detail)
        if (stat == 0) then
          call put([real(s1, c_double)])
          call put(real(w1(1:n), c_double))
        end if
      else
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps_f32(n)
        m = take_int(); call take_kij_f32(m)
        mixture_f32 = cubiceos_mixture_of_f32(comps_f32(1:n), code, kij_f32(1:m))
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        w1_f32 = 0
        s1_f32 = 0
        stat = cubiceos_dew_pressure_f32(mixture_f32, v1_f32(1:n), r1_f32, w1_f32(1:n), s1_f32, &
            detail)
        if (stat == 0) then
          call put([real(s1_f32, c_double)])
          call put(real(w1_f32(1:n), c_double))
        end if
      end if
    case (36)
      if (double) then
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps(n)
        m = take_int(); call take_kij(m)
        mixture = cubiceos_mixture_of(comps(1:n), code, kij(1:m))
        call take_vector(v1, n)
        r1 = real(take(), c_double)
        r2 = real(take(), c_double)
        w1 = 0
        w2 = 0
        flash = rm_cubiceos_flash(0, 0, 0, 0, 0)
        stat = cubiceos_pt_flash(mixture, v1(1:n), r1, r2, w1(1:n), w2(1:n), flash, detail)
        if (stat == 0) then
          call put([real(flash%phase, c_double), real(flash%v, c_double), &
          real(flash%z_liquid, c_double), real(flash%z_vapor, c_double), &
          real(flash%iterations, c_double)])
          call put(real(w1(1:n), c_double))
          call put(real(w2(1:n), c_double))
        end if
      else
        code = int(take_int(), c_int32_t)
        n = take_int(); call take_comps_f32(n)
        m = take_int(); call take_kij_f32(m)
        mixture_f32 = cubiceos_mixture_of_f32(comps_f32(1:n), code, kij_f32(1:m))
        call take_vector_f32(v1_f32, n)
        r1_f32 = real(take(), c_float)
        r2_f32 = real(take(), c_float)
        w1_f32 = 0
        w2_f32 = 0
        flash_f32 = rm_cubiceos_flash_f32(0, 0, 0, 0, 0)
        stat = cubiceos_pt_flash_f32(mixture_f32, v1_f32(1:n), r1_f32, r2_f32, w1_f32(1:n), &
            w2_f32(1:n), flash_f32, detail)
        if (stat == 0) then
          call put([real(flash_f32%phase, c_double), real(flash_f32%v, c_double), &
          real(flash_f32%z_liquid, c_double), real(flash_f32%z_vapor, c_double), &
          real(flash_f32%iterations, c_double)])
          call put(real(w1_f32(1:n), c_double))
          call put(real(w2_f32(1:n), c_double))
        end if
      end if
    case default
      error stop "replay: unknown function number"
    end select

  contains

    subroutine take_comps(count)
      integer, intent(in) :: count

      do i = 1, count
        comps(i)%tc = take()
        comps(i)%pc = take()
        comps(i)%omega = take()
      end do
    end subroutine take_comps

    subroutine take_comps_f32(count)
      integer, intent(in) :: count

      do i = 1, count
        comps_f32(i)%tc = real(take(), c_float)
        comps_f32(i)%pc = real(take(), c_float)
        comps_f32(i)%omega = real(take(), c_float)
      end do
    end subroutine take_comps_f32

    subroutine take_kij(count)
      integer, intent(in) :: count

      do i = 1, count
        kij(i) = take()
      end do
    end subroutine take_kij

    subroutine take_kij_f32(count)
      integer, intent(in) :: count

      do i = 1, count
        kij_f32(i) = real(take(), c_float)
      end do
    end subroutine take_kij_f32

    subroutine take_vector(vector, count)
      real(c_double), intent(inout) :: vector(:)
      integer, intent(in) :: count
      integer :: j

      do j = 1, count
        vector(j) = take()
      end do
    end subroutine take_vector

    subroutine take_vector_f32(vector, count)
      real(c_float), intent(inout) :: vector(:)
      integer, intent(in) :: count
      integer :: j

      do j = 1, count
        vector(j) = real(take(), c_float)
      end do
    end subroutine take_vector_f32

  end subroutine call_function

end module replay_cases

program replay
  use, intrinsic :: iso_fortran_env, only: int64
  use replay_cases
  implicit none

  character(len=300000) :: line
  character(len=4096) :: path
  character(len=1), parameter :: TAB = achar(9)
  character(len=64) :: fields(8)
  integer :: unit, io, i, first, last, number, status, lines, expected, failures
  logical :: seen(0:N_FUNCTIONS - 1, 2), double
  integer(c_int32_t) :: stat
  integer(int64) :: want(MAX_VALUES)
  integer :: n_want, bounds(2, 8)
  type(rm_cubiceos_error_detail) :: detail
  character(len=:), allocatable :: field
  logical :: same

  call get_environment_variable("RICEMATH_CUBIC_EOS_RESULTS", path, status=io)
  if (io /= 0) error stop "replay: RICEMATH_CUBIC_EOS_RESULTS is not set"
  open (newunit=unit, file=trim(path), status="old", action="read", iostat=io)
  if (io /= 0) error stop "replay: cannot open the results file"

  lines = 0
  expected = -1
  failures = 0
  seen = .false.
  do
    read (unit, "(a)", iostat=io) line
    if (io /= 0) exit
    if (line(1:4) == "END ") then
      read (line(5:), *) expected
      cycle
    end if
    if (line(1:1) /= "R") cycle
    lines = lines + 1
    first = 1
    do i = 1, 8
      last = index(line(first:), TAB)
      if (i == 8 .or. last == 0) last = len_trim(line(first:)) + 1
      bounds(:, i) = [first, first + last - 2]
      first = first + last
    end do
    do i = 1, 8
      fields(i) = ""
      if (i /= 5 .and. i /= 6) fields(i) = line(bounds(1, i):bounds(2, i))
    end do
    read (fields(3), *) number
    read (fields(7), *) status
    double = fields(2) == "f64"
    call decode(line(bounds(1, 5):bounds(2, 5)), want, n_want)
    args(1:n_want) = transfer(want(1:n_want), args, n_want)
    n_args = n_want
    call decode(line(bounds(1, 6):bounds(2, 6)), want, n_want)

    position = 0
    n_got = 0
    call call_function(number, double, stat, detail)
    seen(number, merge(1, 2, double)) = .true.
    field = cubiceos_text(detail%field)
    if (len(field) == 0) field = "-"

    same = position == n_args .and. n_got == n_want .and. field == trim(fields(8))
    same = same .and. mod(stat, 256) == mod(status, 256) .and. ((stat >= 256) .eqv. (status >= 256))
    if (same) same = all(transfer(got(1:n_got), want, n_got) == want(1:n_want))
    if (.not. same) then
      failures = failures + 1
      if (failures <= 10) print *, "differs: ", trim(fields(4)), " ", trim(fields(2)), &
        " function ", number, " status ", stat, " want ", status, " field ", field
    end if
  end do
  close (unit)

  if (lines /= expected) error stop "replay: the count of R lines differs from END"
  if (.not. all(seen)) error stop "replay: a function has no row"
  print *, "replay: rows ", lines, " differences ", failures
  if (failures > 0) error stop 1

contains

  subroutine decode(text, values, count)
    character(len=*), intent(in) :: text
    integer(int64), intent(out) :: values(:)
    integer, intent(out) :: count
    integer :: start

    count = 0
    if (text == "-") return
    do start = 1, len(text), 17
      count = count + 1
      read (text(start:start + 15), "(z16)") values(count)
    end do
  end subroutine decode

end program replay
