!> Replays tests/data/flash_energy.tsv, critical_replay.tsv and envelope.tsv (read in place) through the PH and PS
!> flash, the critical point and the phase envelope functions, and tests one invalid input of each.
!> The folder of the files is in the environment variable RICEMATH_CUBIC_EOS_DATA (default ../tests/data).
!> The test components are read from ../fixtures/cases.tsv next to that folder.
program energy
  use, intrinsic :: iso_c_binding
  use ricemath_cubiceos
  implicit none

  integer, parameter :: MAXF = 16, MAXN = 4, FIELD = 512
  integer :: failures = 0, rows = 0
  character(len=:), allocatable :: folder

  call get_folder()
  call replay_flash()
  call replay_critical()
  call replay_envelope()
  call smoke_f32()
  call invalid_inputs()
  print "(a,i0,a,i0)", "energy rows ", rows, " failures ", failures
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
    character(len=FIELD), intent(out) :: parts(MAXF)
    integer, intent(out) :: count
    integer :: start, i, n

    count = 0
    parts = ""
    start = 1
    n = len_trim(text)
    do i = 1, n + 1
      if (i > n) then
        count = count + 1
        if (count > MAXF) error stop "too many fields"
        if (i > start) parts(count) = text(start:i - 1)
      else if (text(i:i) == sep) then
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

  !> The numbers of a list with the separator.
  subroutine numbers(text, sep, values, count)
    character(len=*), intent(in) :: text
    character(len=1), intent(in) :: sep
    real(c_double), intent(out) :: values(MAXF)
    integer, intent(out) :: count
    character(len=FIELD) :: parts(MAXF)
    integer :: i

    call split(text, sep, parts, count)
    values = 0.0_c_double
    do i = 1, count
      values(i) = num(parts(i))
    end do
  end subroutine numbers

  function close_to(got, want, rel, floor) result(ok)
    real(c_double), intent(in) :: got(:), want(:), rel, floor
    logical :: ok

    ok = size(got) == size(want)
    if (ok) ok = all(abs(got - want) <= floor + rel * abs(want))
  end function close_to

  !> Reads the test components of one case of ../fixtures/cases.tsv: n, tc, pc, omega, kij (row-major) and z.
  subroutine load_case(code, n, tc, pc, omega, kij, nkij, z)
    integer, intent(in) :: code
    integer, intent(out) :: n, nkij
    real(c_double), intent(out) :: tc(MAXF), pc(MAXF), omega(MAXF), kij(MAXF), z(MAXF)
    character(len=4096) :: line
    character(len=FIELD) :: f(MAXF)
    integer :: unit, ios, nf, dummy

    n = 0
    nkij = 0
    open (newunit=unit, file=folder // "/../fixtures/cases.tsv", status="old", action="read", iostat=ios)
    call expect(ios == 0, "open cases.tsv")
    if (ios /= 0) return
    do
      read (unit, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. line(1:4) == "case") cycle
      call split(line, achar(9), f, nf)
      if (nf /= 3) cycle
      if (int(num(f(1))) /= code) cycle
      select case (trim(f(2)))
      case ("tc")
        call numbers(f(3), ",", tc, n)
      case ("pc")
        call numbers(f(3), ",", pc, dummy)
      case ("omega")
        call numbers(f(3), ",", omega, dummy)
      case ("kij")
        if (trim(f(3)) /= "-") call numbers(f(3), ",", kij, nkij)
      case ("x")
        call numbers(f(3), ",", z, dummy)
      end select
    end do
    close (unit)
  end subroutine load_case

  subroutine replay_flash()
    character(len=4096) :: line
    character(len=FIELD) :: f(MAXF)
    type(rm_cubiceos_component), target :: comps(MAXN)
    real(c_double), target :: kij(MAXF)
    real(c_double) :: tc(MAXF), pc(MAXF), omega(MAXF), z(MAXF), coeff(3 * MAXN), ref(4 * MAXN)
    real(c_double) :: x(MAXN), y(MAXN), want(MAXF), t, t_ref(1)
    type(rm_cubiceos_mixture) :: mixture
    type(rm_cubiceos_flash) :: fl
    type(rm_cubiceos_error_detail) :: detail
    integer :: unit, ios, nf, n, nkij, i, nw
    integer(c_int32_t) :: stat

    open (newunit=unit, file=folder // "/flash_energy.tsv", status="old", action="read", iostat=ios)
    call expect(ios == 0, "open flash_energy.tsv")
    if (ios /= 0) return
    do
      read (unit, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. line(1:8) == "function") cycle
      call split(line, achar(9), f, nf)
      call load_case(int(num(f(3))), n, tc, pc, omega, kij, nkij, z)
      do i = 1, n
        comps(i) = rm_cubiceos_component(tc(i), pc(i), omega(i))
        coeff(3 * (i - 1) + 1:3 * i) = [30.0_c_double + 5.0_c_double * (i - 1), 0.01_c_double, 0.00001_c_double]
        ref(4 * (i - 1) + 1:4 * i) = [300.0_c_double, 1.0e5_c_double, 100.0_c_double * (i - 1), real(i - 1, c_double)]
      end do
      mixture = cubiceos_mixture_of(comps(1:n), int(num(f(2)), c_int32_t), kij(1:nkij))
      t = num(f(5))
      if (trim(f(1)) == "ph_flash") then
        stat = cubiceos_ph_flash(mixture, z(1:n), coeff(1:3 * n), ref(1:4 * n), num(f(6)), num(f(7)), &
            0.95_c_double * t, 1.05_c_double * t, x(1:n), y(1:n), t_ref(1), fl, detail)
      else
        stat = cubiceos_ps_flash(mixture, z(1:n), coeff(1:3 * n), ref(1:4 * n), num(f(6)), num(f(7)), &
            0.95_c_double * t, 1.05_c_double * t, x(1:n), y(1:n), t_ref(1), fl, detail)
      end if
      call expect(stat == CUBICEOS_OK, trim(f(1)) // " status")
      if (stat == CUBICEOS_OK) then
        call expect(close_to([t_ref(1)], [t], 2.0e-8_c_double, 1.0e-8_c_double), trim(f(1)) // " t")
        call expect(close_to([fl%v, fl%z_liquid, fl%z_vapor], [num(f(9)), num(f(10)), num(f(11))], &
            2.0e-8_c_double, 1.0e-8_c_double), trim(f(1)) // " v and z")
        call numbers(f(12), "~", want, nw)
        call expect(close_to(x(1:n), want(1:nw), 2.0e-8_c_double, 1.0e-8_c_double), trim(f(1)) // " x")
        call numbers(f(13), "~", want, nw)
        call expect(close_to(y(1:n), want(1:nw), 2.0e-8_c_double, 1.0e-8_c_double), trim(f(1)) // " y")
      end if
      rows = rows + 1
    end do
    close (unit)
  end subroutine replay_flash

  subroutine replay_critical()
    character(len=4096) :: line
    character(len=FIELD) :: f(MAXF)
    type(rm_cubiceos_component), target :: comps(MAXN)
    real(c_double), target :: kij(MAXF)
    real(c_double) :: tc(MAXF), pc(MAXF), omega(MAXF), z(MAXF), out(3), want(3)
    type(rm_cubiceos_mixture) :: mixture
    type(rm_cubiceos_error_detail) :: detail
    integer :: unit, ios, nf, n, nkij, i
    integer(c_int32_t) :: stat

    open (newunit=unit, file=folder // "/critical_replay.tsv", status="old", action="read", iostat=ios)
    call expect(ios == 0, "open critical_replay.tsv")
    if (ios /= 0) return
    do
      read (unit, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. line(1:8) == "function") cycle
      call split(line, achar(9), f, nf)
      if (trim(f(1)) /= "critical_point" .and. trim(f(1)) /= "critical_point_from") cycle
      call load_case(int(num(f(3))), n, tc, pc, omega, kij, nkij, z)
      do i = 1, n
        comps(i) = rm_cubiceos_component(tc(i), pc(i), omega(i))
      end do
      mixture = cubiceos_mixture_of(comps(1:n), int(num(f(2)), c_int32_t), kij(1:nkij))
      want = [num(f(4)), num(f(5)), num(f(6))]
      if (trim(f(1)) == "critical_point") then
        stat = cubiceos_critical_point(mixture, z(1:n), out, detail)
      else
        stat = cubiceos_critical_point_from(mixture, z(1:n), 1.01_c_double * want(1), 1.01_c_double * want(3), out, detail)
      end if
      call expect(stat == CUBICEOS_OK, trim(f(1)) // " status")
      if (stat == CUBICEOS_OK) call expect(close_to(out, want, 1.0e-5_c_double, 0.0_c_double), trim(f(1)) // " value")
      rows = rows + 1
    end do
    close (unit)
  end subroutine replay_critical

  subroutine replay_envelope()
    integer, parameter :: NPOINTS = 8
    character(len=4096) :: line
    character(len=FIELD) :: f(MAXF)
    type(rm_cubiceos_component), target :: comps(MAXN)
    real(c_double), target :: kij(MAXF)
    real(c_double) :: tc(MAXF), pc(MAXF), omega(MAXF), z(MAXF), points(4 * NPOINTS), inc(MAXN * NPOINTS), want(MAXF)
    type(rm_cubiceos_mixture) :: mixture
    type(rm_cubiceos_error_detail) :: detail
    integer(c_size_t) :: sizes(3)
    integer :: unit, ios, nf, n, nkij, i, k, nw
    integer(c_int32_t) :: stat

    open (newunit=unit, file=folder // "/envelope.tsv", status="old", action="read", iostat=ios)
    call expect(ios == 0, "open envelope.tsv")
    if (ios /= 0) return
    do
      read (unit, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. line(1:8) == "function") cycle
      call split(line, achar(9), f, nf)
      if (trim(f(5)) /= "64") cycle
      call load_case(2, n, tc, pc, omega, kij, nkij, z)
      do i = 1, n
        comps(i) = rm_cubiceos_component(tc(i), pc(i), omega(i))
      end do
      mixture = cubiceos_mixture_of(comps(1:n), int(num(f(2)), c_int32_t), kij(1:nkij))
      stat = cubiceos_phase_envelope_size(int(n, c_size_t), int(NPOINTS, c_size_t), sizes(1:2), detail)
      call expect(stat == CUBICEOS_OK, "envelope replay size status")
      call expect(all(sizes(1:2) == [4_c_size_t * NPOINTS, int(n, c_size_t) * NPOINTS]), "replay lengths")

      if (trim(f(1)) == "phase_envelope") then
        stat = cubiceos_phase_envelope(mixture, z(1:n), 180.0_c_double, points, inc(1:n * NPOINTS), sizes, detail)
      else
        stat = cubiceos_phase_envelope_with_options(mixture, z(1:n), 180.0_c_double, int(num(f(4)), c_int32_t), &
            1.0_c_double / 32.0_c_double, int(NPOINTS, c_size_t), points, inc(1:n * NPOINTS), sizes, detail)
      end if
      call expect(stat == CUBICEOS_OK, trim(f(1)) // " status")
      if (stat == CUBICEOS_OK) then
        k = int(num(f(6)))
        call numbers(f(8), ",", want, nw)
        call expect(close_to([points(4 * k + 1), points(4 * k + 2), inc(n * k + 1:n * k + n)], want(1:nw), &
            32768.0_c_double * epsilon(1.0_c_double), 0.0_c_double), trim(f(1)) // " point")
      end if
      rows = rows + 1
    end do
    close (unit)
  end subroutine replay_envelope

  subroutine smoke_f32()
    type(rm_cubiceos_component_f32), target :: comps(2)
    type(rm_cubiceos_mixture_f32) :: mixture
    type(rm_cubiceos_error_detail) :: detail
    real(c_float) :: z(2), out(3), pts(32), inc(16)
    real(c_double) :: pd(32), id(16)
    type(rm_cubiceos_component), target :: dc(2)
    type(rm_cubiceos_mixture) :: dmix
    integer(c_size_t) :: sizes(3)
    integer(c_int32_t) :: stat

    comps(1) = rm_cubiceos_component_f32(190.564_c_float, 4.5992e6_c_float, 0.01142_c_float)
    comps(2) = rm_cubiceos_component_f32(425.125_c_float, 3.796e6_c_float, 0.201_c_float)
    dc(1) = rm_cubiceos_component(real(comps(1)%tc, c_double), real(comps(1)%pc, c_double), real(comps(1)%omega, c_double))
    dc(2) = rm_cubiceos_component(real(comps(2)%tc, c_double), real(comps(2)%pc, c_double), real(comps(2)%omega, c_double))
    dmix = cubiceos_mixture_of(dc, CUBICEOS_FAMILY_PR)
    mixture = cubiceos_mixture_of_f32(comps, CUBICEOS_FAMILY_PR)
    z = [0.4_c_float, 0.6_c_float]
    stat = cubiceos_phase_envelope_f32(mixture, z, 180.0_c_float, pts, inc, sizes, detail)
    call expect(stat == CUBICEOS_OK, "phase_envelope_f32 status")
    ! Given envelope buffers, when querying lengths, then sizes match their allocated lengths.
    stat = cubiceos_phase_envelope_size(2_c_size_t, 8_c_size_t, sizes(1:2), detail)
    call expect(stat == CUBICEOS_OK, "phase_envelope_size status")
    call expect(all(sizes(1:2) == [size(pd, kind=c_size_t), size(id, kind=c_size_t)]), "envelope lengths")
    stat = cubiceos_phase_envelope_size(0_c_size_t, 8_c_size_t, sizes(1:2), detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "phase_envelope_size n")
    stat = cubiceos_phase_envelope_size(2_c_size_t, 0_c_size_t, sizes(1:2), detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "phase_envelope_size points")
    stat = cubiceos_phase_envelope_size(2_c_size_t, huge(1_c_size_t), sizes(1:2), detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "phase_envelope_size capacity")
    call expect(all(sizes(1:2) == [size(pd, kind=c_size_t), size(id, kind=c_size_t)]), "lengths unchanged")
    stat = cubiceos_phase_envelope(dmix, real(z, c_double), 180.0_c_double, pd, id, sizes, detail)
    call expect(stat == CUBICEOS_OK, "phase_envelope status")
    call expect(close_to(real(pts(1:2), c_double), pd(1:2), 3.0e-3_c_double, 0.0_c_double), "phase_envelope_f32 value")
    stat = cubiceos_critical_point_f32(mixture, [0.0_c_float, 0.0_c_float], out, detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "critical_point_f32 z")
    rows = rows + 2
  end subroutine smoke_f32

  subroutine invalid_inputs()
    type(rm_cubiceos_component), target :: comps(2)
    type(rm_cubiceos_mixture) :: mixture
    type(rm_cubiceos_flash) :: fl
    type(rm_cubiceos_error_detail) :: detail
    real(c_double) :: z(2), zero(2), x(2), y(2), out(3), t_out, pts(32), inc(16), vals(11)
    integer(c_size_t) :: sizes(3)
    integer(c_int32_t) :: stat

    comps(1) = rm_cubiceos_component(190.564_c_double, 4.5992e6_c_double, 0.01142_c_double)
    comps(2) = rm_cubiceos_component(425.125_c_double, 3.796e6_c_double, 0.201_c_double)
    mixture = cubiceos_mixture_of(comps, CUBICEOS_FAMILY_PR)
    z = 0.5_c_double
    zero = 0.0_c_double
    out = 7.0_c_double
    stat = cubiceos_critical_point(mixture, zero, out, detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT .and. all(out == 7.0_c_double), "critical_point z")
    stat = cubiceos_critical_point_from(mixture, z, -1.0_c_double, 1.0e-4_c_double, out, detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "critical_point_from t_guess")
    stat = cubiceos_ph_flash(mixture, z, [30.0_c_double, 0.01_c_double, 1.0e-5_c_double], &
        [300.0_c_double, 1.0e5_c_double, 0.0_c_double, 0.0_c_double], 1.0e5_c_double, 1.0_c_double, &
        250.0_c_double, 400.0_c_double, x, y, t_out, fl, detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "ph_flash short tables")
    stat = cubiceos_ps_flash(mixture, z, [30.0_c_double, 0.01_c_double, 1.0e-5_c_double], &
        [300.0_c_double, 1.0e5_c_double, 0.0_c_double, 0.0_c_double], -1.0_c_double, 1.0_c_double, &
        250.0_c_double, 400.0_c_double, x, y, t_out, fl, detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "ps_flash p")
    stat = cubiceos_phase_envelope(mixture, z, -1.0_c_double, pts, inc, sizes, detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "phase_envelope t")
    stat = cubiceos_phase_envelope_with_options(mixture, z, 180.0_c_double, 0_c_int32_t, 0.0_c_double, 8_c_size_t, &
        pts, inc, sizes, detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "phase_envelope_with_options step")
    stat = cubiceos_full_phase_envelope(mixture, z, 250.0_c_double, 1.0_c_double / 32.0_c_double, 400_c_size_t, &
        pts, inc, sizes(1:2), vals, detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "full_phase_envelope short buffer")
    rows = rows + 7
  end subroutine invalid_inputs

end program energy
