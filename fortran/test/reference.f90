!> Replays the reference rows of tests/data/alpha.tsv and tests/data/mixing_ge.tsv (read in place)
!> through the alpha, mixing-rule, kij and stable-flash functions, and tests one invalid input of each.
!> The folder of the files is in the environment variable RICEMATH_CUBIC_EOS_DATA (default ../tests/data).
program reference
  use, intrinsic :: iso_c_binding
  use ricemath_cubiceos
  implicit none

  integer, parameter :: MAXF = 16, MAXN = 4
  integer :: failures = 0, rows = 0
  character(len=:), allocatable :: folder

  call get_folder()
  call replay_alpha()
  call replay_ge()
  call stable_flash_agrees()
  call invalid_inputs()
  print "(a,i0,a,i0)", "reference rows ", rows, " failures ", failures
  if (failures /= 0) stop 1

contains

  subroutine get_folder()
    character(len=512) :: buffer
    integer :: n

    call get_environment_variable("RICEMATH_CUBIC_EOS_DATA", buffer, n)
    if (n > 0) then
      folder = trim(buffer)
    else
      folder = "../tests/data"
    end if
  end subroutine get_folder

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what

    if (.not. ok) then
      failures = failures + 1
      print "(a,a)", "FAIL ", what
    end if
  end subroutine expect

  !> Splits text at the separator; the fields are in parts(1:count).
  subroutine split(text, sep, parts, count)
    character(len=*), intent(in) :: text
    character(len=1), intent(in) :: sep
    character(len=64), intent(out) :: parts(MAXF)
    integer, intent(out) :: count
    integer :: start, i

    count = 0
    parts = ""
    start = 1
    do i = 1, len_trim(text) + 1
      if (i > len_trim(text) .or. text(min(i, len(text)):min(i, len(text))) == sep) then
        count = count + 1
        if (count > MAXF) error stop "too many fields"
        if (i > start) parts(count) = text(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine split

  function num(text) result(value)
    character(len=*), intent(in) :: text
    real(c_double) :: value

    read (text, *) value
  end function num

  function close_to(got, want, rel, floor) result(ok)
    real(c_double), intent(in) :: got, want, rel, floor
    logical :: ok

    ok = abs(got - want) <= rel * max(abs(want), floor)
  end function close_to

  subroutine replay_alpha()
    character(len=4096) :: line
    character(len=64) :: f(MAXF), cs(MAXF), cv(MAXF), xs(MAXF)
    type(rm_cubiceos_component), target :: comps(MAXN)
    type(rm_cubiceos_mixture) :: mixture
    type(rm_cubiceos_error_detail) :: detail
    real(c_double) :: forms(4 * MAXN), x(MAXN), kij(MAXN * MAXN), out(MAXN), res(3), got, want
    real(c_double) :: t, arg, kval
    integer :: unit, ios, nf, nc, nx, i, j, idx, form, family, phase
    integer(c_int32_t) :: stat
    target :: kij

    open (newunit=unit, file=folder // "/alpha.tsv", status="old", action="read", iostat=ios)
    call expect(ios == 0, "open alpha.tsv")
    if (ios /= 0) return
    do
      read (unit, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. line(1:8) == "function") cycle
      call split(line, achar(9), f, nf)
      call expect(nf == 14, "alpha row width")
      family = merge(CUBICEOS_FAMILY_SRK, CUBICEOS_FAMILY_PR, trim(f(2)) == "Srk")
      form = merge(0, merge(1, 2, trim(f(3)) == "twu"), trim(f(3)) == "rk")
      call split(f(7), ";", cs, nc)
      do i = 1, nc
        call split(cs(i), ":", cv, nf)
        comps(i) = rm_cubiceos_component(num(cv(1)), num(cv(2)), num(cv(3)))
      end do
      call split(f(8), ";", xs, nx)
      do i = 1, nx
        x(i) = num(xs(i))
      end do
      kval = num(f(9))
      kij = 0.0_c_double
      do i = 1, nc
        do j = 1, nc
          if (i /= j) kij(nc * (i - 1) + j) = kval
        end do
      end do
      t = num(f(10))
      arg = num(f(11))
      phase = merge(CUBICEOS_PHASE_LIQUID, CUBICEOS_PHASE_VAPOR, trim(f(12)) == "Liquid")
      idx = int(num(f(13)))
      want = num(f(14))
      do i = 1, nc
        forms(4 * i - 3:4 * i) = [real(form, c_double), num(f(4)), num(f(5)), num(f(6))]
      end do
      mixture = cubiceos_mixture_of(comps(1:nc), family, kij(1:nc * nc))
      stat = -1
      got = huge(1.0_c_double)
      select case (trim(f(1)))
      case ("alpha_derivs")
        stat = cubiceos_alpha_derivs(form, num(f(4)), num(f(5)), num(f(6)), comps(1)%tc, t, res, detail)
        got = res(idx + 1)
      case ("pure_a_derivs")
        stat = cubiceos_pure_a_derivs(family, form, num(f(4)), num(f(5)), num(f(6)), comps(1), t, res, detail)
        got = res(idx + 1)
      case ("pressure_alpha")
        stat = cubiceos_pressure_alpha(family, form, num(f(4)), num(f(5)), num(f(6)), comps(1), t, arg, got, detail)
      case ("z_alpha")
        stat = cubiceos_z_alpha(family, form, num(f(4)), num(f(5)), num(f(6)), comps(1), t, arg, phase, got, detail)
      case ("ln_phi_alpha")
        stat = cubiceos_ln_phi_alpha(family, form, num(f(4)), num(f(5)), num(f(6)), comps(1), t, arg, phase, got, detail)
      case ("mixture_pressure_alpha")
        stat = cubiceos_mixture_pressure_alpha(mixture, forms(1:4 * nc), x(1:nx), t, arg, got, detail)
      case ("mixture_z_alpha")
        stat = cubiceos_mixture_z_alpha(mixture, forms(1:4 * nc), x(1:nx), t, arg, phase, got, detail)
      case ("mixture_ln_phi_alpha")
        stat = cubiceos_mixture_ln_phi_alpha(mixture, forms(1:4 * nc), x(1:nx), t, arg, phase, out(1:nc + 1), detail)
        got = out(idx + 1)
      case default
        call expect(.false., "unknown function " // trim(f(1)))
      end select
      rows = rows + 1
      call expect(stat == CUBICEOS_OK .and. close_to(got, want, 1.0e-9_c_double, 1.0e-3_c_double), trim(f(1)) // " row")
    end do
    close (unit)
  end subroutine replay_alpha

  subroutine replay_ge()
    ! The inputs of tests/mixing_ge.rs; the generator tools/oracle/gen_mixing_ge.py uses the same inputs.
    real(c_double), parameter :: PAIRS(3, 2, 2) = reshape([ &
        190.564_c_double, 4.5992e6_c_double, 0.01142_c_double, 425.125_c_double, 3.796e6_c_double, 0.201_c_double, &
        304.13_c_double, 7.3773e6_c_double, 0.22394_c_double, 369.83_c_double, 4.248e6_c_double, 0.1523_c_double], &
        [3, 2, 2])
    real(c_double), parameter :: KA(4) = [0.0_c_double, 0.03_c_double, 0.01_c_double, 0.0_c_double]
    real(c_double), parameter :: KB(4) = [0.0_c_double, 1.0e-4_c_double, -5.0e-5_c_double, 0.0_c_double]
    real(c_double), parameter :: KC(4) = [0.0_c_double, 2.0_c_double, -1.0_c_double, 0.0_c_double]
    real(c_double), parameter :: MARGULES = 0.3_c_double
    character(len=4096) :: line
    character(len=64) :: f(MAXF)
    type(rm_cubiceos_component) :: comps(2)
    type(rm_cubiceos_error_detail) :: detail
    real(c_double) :: x(2), lng(2), ab(2), phi(3), o(3), t, p, x1, ge, kv
    integer :: unit, ios, nf, pair, method, i, j
    integer(c_int32_t) :: stat

    open (newunit=unit, file=folder // "/mixing_ge.tsv", status="old", action="read", iostat=ios)
    call expect(ios == 0, "open mixing_ge.tsv")
    if (ios /= 0) return
    do
      read (unit, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. line(1:8) == "function") cycle
      call split(line, achar(9), f, nf)
      pair = int(num(f(3))) + 1
      do i = 1, 2
        comps(i) = rm_cubiceos_component(PAIRS(1, i, pair), PAIRS(2, i, pair), PAIRS(3, i, pair))
      end do
      t = num(f(4))
      p = num(f(5))
      x1 = num(f(6))
      x = [x1, 1.0_c_double - x1]
      ge = 8.31446261815324_c_double * t * MARGULES * x(1) * x(2)
      lng = [MARGULES * x(2) * x(2), MARGULES * x(1) * x(1)]
      select case (trim(f(7)))
      case ("vdw")
        method = 0
      case ("hv")
        method = 1
      case default
        method = 2
      end select
      do i = 1, 3
        o(i) = num(f(7 + i))
      end do
      if (trim(f(1)) == "ln_phi_ge") then
        stat = cubiceos_ge_ln_phi(method, int(num(f(2)), c_int32_t), comps, KA, KB, KC, x, t, p, &
            CUBICEOS_PHASE_VAPOR, ge, lng, phi, detail)
        call expect(stat == CUBICEOS_OK, "ge_ln_phi status")
        call expect(all(abs(phi(1:2) - o(1:2)) <= 1.0e-9_c_double * abs(o(1:2)) + 1.0e-12_c_double), "ge_ln_phi row")
      else
        stat = cubiceos_ge_params(method, int(num(f(2)), c_int32_t), comps, KA, KB, KC, x, t, ge, lng, ab, detail)
        call expect(stat == CUBICEOS_OK, "ge_params status")
        call expect(all(abs(ab - o(1:2)) <= 1.0e-9_c_double * abs(o(1:2)) + 1.0e-12_c_double), "ge_params row")
      end if
      rows = rows + 1
      ! kij_value for the same pair and temperature: A + B t + C / t.
      i = 1 + mod(rows, 2)
      j = 3 - i
      stat = cubiceos_kij_value(2_c_size_t, KA, KB, KC, int(i - 1, c_size_t), int(j - 1, c_size_t), t, kv, detail)
      call expect(stat == CUBICEOS_OK, "kij_value status")
      call expect(close_to(kv, KA(2 * (i - 1) + j) + KB(2 * (i - 1) + j) * t + KC(2 * (i - 1) + j) / t, &
          1.0e-12_c_double, 1.0e-12_c_double), "kij_value row")
    end do
    close (unit)
  end subroutine replay_ge

  subroutine stable_flash_agrees()
    type(rm_cubiceos_component), target :: comps(2)
    type(rm_cubiceos_mixture) :: mixture
    type(rm_cubiceos_flash) :: a, b
    real(c_double) :: z(2), xa(2), ya(2), xb(2), yb(2)
    integer(c_int32_t) :: s1, s2

    comps(1) = rm_cubiceos_component(190.564_c_double, 4.5992e6_c_double, 0.01142_c_double)
    comps(2) = rm_cubiceos_component(425.125_c_double, 3.796e6_c_double, 0.201_c_double)
    mixture = cubiceos_mixture_of(comps, CUBICEOS_FAMILY_PR)
    z = [0.4_c_double, 0.6_c_double]
    s1 = cubiceos_pt_flash(mixture, z, 250.0_c_double, 3.0e6_c_double, xa, ya, a)
    s2 = cubiceos_pt_flash_stable(mixture, z, 250.0_c_double, 3.0e6_c_double, xb, yb, b)
    call expect(s1 == CUBICEOS_OK .and. s2 == CUBICEOS_OK, "pt_flash_stable status")
    call expect(a%phase == b%phase, "pt_flash_stable phase")
    call expect(all(abs(xa - xb) <= 1.0e-6_c_double) .and. all(abs(ya - yb) <= 1.0e-6_c_double), &
        "pt_flash_stable compositions")
    rows = rows + 1
  end subroutine stable_flash_agrees

  subroutine invalid_inputs()
    type(rm_cubiceos_component), target :: comps(2)
    type(rm_cubiceos_mixture) :: mixture
    type(rm_cubiceos_flash) :: fl
    type(rm_cubiceos_error_detail) :: detail
    real(c_double) :: res(3), v, z(2), x(2), y(2), k(4), phi(3), ab(2), lng(2)
    integer(c_int32_t) :: stat

    comps(1) = rm_cubiceos_component(190.564_c_double, 4.5992e6_c_double, 0.01142_c_double)
    comps(2) = rm_cubiceos_component(425.125_c_double, 3.796e6_c_double, 0.201_c_double)
    mixture = cubiceos_mixture_of(comps, CUBICEOS_FAMILY_PR)
    z = 0.5_c_double
    k = 0.0_c_double
    lng = 0.0_c_double
    v = 7.0_c_double

    stat = cubiceos_alpha_derivs(7_c_int32_t, 0.0_c_double, 0.0_c_double, 0.0_c_double, 190.0_c_double, 200.0_c_double, res)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "alpha_derivs form")
    stat = cubiceos_pure_a_derivs(CUBICEOS_FAMILY_PR, 0_c_int32_t, 0.0_c_double, 0.0_c_double, 0.0_c_double, &
        comps(1), -1.0_c_double, res, detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT .and. cubiceos_text(detail%field) == "t", &
        "pure_a_derivs t")
    stat = cubiceos_pressure_alpha(CUBICEOS_FAMILY_PR, 0_c_int32_t, 0.0_c_double, 0.0_c_double, 0.0_c_double, &
        comps(1), 300.0_c_double, -1.0_c_double, v)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT .and. v == 7.0_c_double, "pressure_alpha v")
    stat = cubiceos_z_alpha(CUBICEOS_FAMILY_PR, 0_c_int32_t, 0.0_c_double, 0.0_c_double, 0.0_c_double, &
        comps(1), 300.0_c_double, -1.0_c_double, CUBICEOS_PHASE_VAPOR, v)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "z_alpha p")
    stat = cubiceos_ln_phi_alpha(CUBICEOS_FAMILY_PR, 0_c_int32_t, 0.0_c_double, 0.0_c_double, 0.0_c_double, &
        comps(1), 300.0_c_double, 1.0e5_c_double, 9_c_int32_t, v)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "ln_phi_alpha phase")
    stat = cubiceos_mixture_pressure_alpha(mixture, [0.0_c_double, 0.0_c_double], z, 300.0_c_double, 1.0e-3_c_double, v)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "mixture_pressure_alpha short forms")
    stat = cubiceos_mixture_z_alpha(mixture, [0.0_c_double, 0.0_c_double], z, 300.0_c_double, 1.0e5_c_double, &
        CUBICEOS_PHASE_VAPOR, v)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "mixture_z_alpha short forms")
    stat = cubiceos_mixture_ln_phi_alpha(mixture, [0.0_c_double, 0.0_c_double], z, 300.0_c_double, 1.0e5_c_double, &
        CUBICEOS_PHASE_VAPOR, phi)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "mixture_ln_phi_alpha short forms")
    stat = cubiceos_ge_params(9_c_int32_t, CUBICEOS_FAMILY_PR, comps, k, k, k, z, 300.0_c_double, 0.0_c_double, lng, ab)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "ge_params method")
    stat = cubiceos_ge_ln_phi(9_c_int32_t, CUBICEOS_FAMILY_PR, comps, k, k, k, z, 300.0_c_double, 1.0e5_c_double, &
        CUBICEOS_PHASE_VAPOR, 0.0_c_double, lng, phi)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "ge_ln_phi method")
    stat = cubiceos_kij_value(2_c_size_t, k, k, k, 5_c_size_t, 0_c_size_t, 300.0_c_double, v)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "kij_value index")
    stat = cubiceos_pt_flash_stable(mixture, z, -1.0_c_double, 1.0e5_c_double, x, y, fl)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "pt_flash_stable t")
    rows = rows + 12
  end subroutine invalid_inputs

end program reference
