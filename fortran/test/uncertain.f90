!> Measured calls: the reference of tests/data/uncertain_reference.tsv, the plain bits, errors and notes.
program uncertain
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_cubiceos
  implicit none

  integer :: failures = 0
  integer :: checked = 0

  call reference_rows()
  call plain_and_identity()
  call errors_and_notes()
  call expect(checked > 100, "reference rows were checked")
  if (failures > 0) then
    print "(a, i0, a)", "uncertain: ", failures, " failures"
    stop 1
  end if
  print "(a, i0, a)", "uncertain: ok, ", checked, " reference rows"

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print "(a, a)", "FAILED: ", what
    end if
  end subroutine expect

  function near(a, b, scale) result(ok)
    real(c_double), intent(in) :: a, b, scale
    logical :: ok
    ok = abs(a - b) <= 1.0e-6_c_double * max(abs(scale), tiny(1.0_c_double)) + 1.0e-300_c_double
  end function near

  function measured(v, sd) result(m)
    real(c_double), intent(in) :: v, sd
    type(rm_cubiceos_measured) :: m
    m = rm_cubiceos_measured(v, sd)
  end function measured

  function component(tc, pc, omega, sd) result(c)
    real(c_double), intent(in) :: tc, pc, omega, sd
    type(rm_cubiceos_component_u) :: c
    c = rm_cubiceos_component_u(measured(tc, sd * tc), measured(pc, sd * pc), measured(omega, sd * 0.01_c_double))
  end function component

  !> Split text at a separator into fields.
  subroutine split(text, separator, fields, count)
    character(len=*), intent(in) :: text
    character(len=1), intent(in) :: separator
    character(len=1024), intent(out) :: fields(16)
    integer, intent(out) :: count
    integer :: i, start
    count = 0
    fields = ""
    start = 1
    do i = 1, len_trim(text) + 1
      if (i > len_trim(text) .or. text(min(i, len(text)):min(i, len(text))) == separator) then
        count = count + 1
        if (count <= 16 .and. i > start) fields(count) = text(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine split

  function number(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double) :: v
    read (text, *) v
  end function number

  subroutine reference_rows()
    character(len=2048) :: line, path
    character(len=1024) :: f(16), g(16), h(16)
    character(len=1) :: tab
    integer :: unit, ios, n, ng, ni, nh, family, phase, k, length
    real(c_double) :: x(8), grad(8), v
    logical :: fixed(8)

    tab = achar(9)
    call get_environment_variable("RICEMATH_CUBIC_EOS_UNCERTAIN_REFERENCE", path, length)
    if (length == 0) path = "../tests/data/uncertain_reference.tsv"
    open (newunit=unit, file=trim(path), status="old", action="read", iostat=ios)
    call expect(ios == 0, "open the reference file")
    if (ios /= 0) return
    do
      read (unit, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. line(1:8) == "function") cycle
      call split(line, tab, f, n)
      if (n < 8) cycle
      ! The columns: function family form phase inputs output value gradient.
      call split(f(5), ",", g, ni)
      call split(f(8), ",", h, nh)
      if (ni > 8 .or. nh /= ni) cycle
      do k = 1, ni
        x(k) = number(g(k))
        grad(k) = number(h(k))
      end do
      v = number(f(7))
      read (f(2), *) family
      phase = 0
      if (trim(f(4)) /= "-") read (f(4), *) phase
      k = 1
      if (trim(f(6)) == "z_v") k = 2
      ng = ni
      fixed = .false.
      call check_row(trim(f(1)), family, phase, k, x(1:ng), v, grad(1:ng), trim(f(3)))
    end do
    close (unit)
  end subroutine reference_rows

  subroutine check_row(name, family, phase, k, x, v, grad, form)
    character(len=*), intent(in) :: name, form
    integer, intent(in) :: family, phase, k
    real(c_double), intent(in) :: x(:), v, grad(:)
    type(rm_cubiceos_measured_out) :: one, two(2)
    type(rm_cubiceos_measured) :: m(8)
    integer(c_int32_t) :: stat, fam, ph
    real(c_double) :: corr(size(x), size(x)), scale
    integer :: i, j
    logical :: done

    fam = int(family, c_int32_t)
    ph = int(phase, c_int32_t)
    if (trim(form) /= "-") return
    do i = 1, size(x)
      m(i) = measured(x(i), 1.0e-9_c_double * abs(x(i)))
    end do
    corr = 0.0_c_double
    do i = 1, size(x)
      corr(i, i) = 1.0_c_double
    end do
    done = .true.
    select case (name)
    case ("wilson_k")
      stat = cubiceos_wilson_k(rm_cubiceos_component_u(m(1), m(2), m(3)), m(4), m(5), one)
    case ("wilson_ln_k")
      stat = cubiceos_wilson_ln_k(rm_cubiceos_component_u(m(1), m(2), m(3)), m(4), m(5), one)
    case ("wilson_pressure")
      stat = cubiceos_wilson_pressure(rm_cubiceos_component_u(m(1), m(2), m(3)), m(4), one)
    case ("ln_phi_shift")
      stat = cubiceos_ln_phi_shift(m(1), m(2), m(3), one)
    case ("pure_b")
      stat = cubiceos_pure_b(fam, rm_cubiceos_component_u(m(1), m(2), m(3)), one)
    case ("z_phase")
      stat = cubiceos_z_phase(fam, m(1), m(2), ph, one)
    case ("saturation_pressure")
      stat = cubiceos_saturation_pressure(fam, rm_cubiceos_component_u(m(1), m(2), m(3)), m(4), one)
    case ("saturation_z")
      stat = cubiceos_saturation_z(fam, rm_cubiceos_component_u(m(1), m(2), m(3)), m(4), two)
      one = two(k)
    case default
      done = .false.
    end select
    if (.not. done) return
    checked = checked + 1
    call expect(stat == CUBICEOS_OK, name // " succeeds")
    if (stat /= CUBICEOS_OK) return
    call expect(near(one%value, v, v), name // " value")
    scale = maxval(abs(grad))
    call expect(size(one%gradient) == size(x), name // " gradient size")
    if (size(one%gradient) /= size(x)) return
    do j = 1, size(x)
      call expect(near(one%gradient(j), grad(j), scale), name // " gradient entry")
    end do
  end subroutine check_row

  subroutine plain_and_identity()
    type(rm_cubiceos_component) :: plain
    type(rm_cubiceos_component_u) :: comp
    type(rm_cubiceos_measured_out) :: a, b, c
    real(c_double) :: k, id(5, 5)
    integer(c_int32_t) :: stat
    integer :: i

    plain = rm_cubiceos_component(190.564_c_double, 4.5992e6_c_double, 0.01142_c_double)
    comp = component(190.564_c_double, 4.5992e6_c_double, 0.01142_c_double, 1.0e-4_c_double)
    stat = cubiceos_wilson_k(plain, 150.0_c_double, 1.0e5_c_double, k)
    call expect(stat == CUBICEOS_OK, "plain call still works")
    stat = cubiceos_wilson_k(comp, measured(150.0_c_double, 0.1_c_double), measured(1.0e5_c_double, 10.0_c_double), a)
    call expect(stat == CUBICEOS_OK, "measured call works")
    call expect(a%value == k, "nominal bits equal the plain call")
    call expect(a%std_dev > 0.0_c_double, "positive standard deviation")
    call expect(a%note == 0, "no note")
    id = 0.0_c_double
    do i = 1, 5
      id(i, i) = 1.0_c_double
    end do
    stat = cubiceos_wilson_k(comp, measured(150.0_c_double, 0.1_c_double), measured(1.0e5_c_double, 10.0_c_double), b, corr=id)
    call expect(stat == CUBICEOS_OK .and. b%std_dev == a%std_dev, "identity correlation is the default")
    id(1, 4) = 0.5_c_double
    id(4, 1) = 0.5_c_double
    stat = cubiceos_wilson_k(comp, measured(150.0_c_double, 0.1_c_double), measured(1.0e5_c_double, 10.0_c_double), c, corr=id)
    call expect(stat == CUBICEOS_OK .and. c%std_dev /= a%std_dev, "correlation changes the deviation")
    ! All inputs exact: zero deviation.
    stat = cubiceos_wilson_k(component(190.564_c_double, 4.5992e6_c_double, 0.01142_c_double, 0.0_c_double), &
        cubiceos_exact(150.0_c_double), cubiceos_exact(1.0e5_c_double), b)
    call expect(stat == CUBICEOS_OK .and. b%std_dev == 0.0_c_double, "exact inputs give zero deviation")
  end subroutine plain_and_identity

  subroutine errors_and_notes()
    type(rm_cubiceos_component_u) :: comp
    type(rm_cubiceos_measured_out) :: a
    type(rm_cubiceos_error_detail) :: detail
    integer(c_int32_t) :: stat
    real(c_double) :: bad(3)

    comp = component(190.564_c_double, 4.5992e6_c_double, 0.01142_c_double, 1.0e-4_c_double)
    bad = [-1.0_c_double, ieee_value(1.0_c_double, ieee_positive_inf), ieee_value(1.0_c_double, ieee_quiet_nan)]
    block
      integer :: i
      do i = 1, 3
        stat = cubiceos_wilson_k(comp, measured(150.0_c_double, bad(i)), measured(1.0e5_c_double, 0.0_c_double), a, detail)
        call expect(stat == CUBICEOS_BAD_STD_DEV, "bad deviation code")
        call expect(cubiceos_text(detail%field) == "std_dev", "bad deviation names std_dev")
      end do
    end block
    ! A nominal error keeps the core reason.
    stat = cubiceos_wilson_k(comp, measured(-1.0_c_double, 0.0_c_double), measured(1.0e5_c_double, 0.0_c_double), a, detail)
    call expect(cubiceos_error_kind(stat) == CUBICEOS_INVALID_INPUT, "nominal error")
    call expect(cubiceos_text(detail%field) == "t", "nominal error names the input")
    ! Success with a near_limit note: T - 2 sd < 0.
    stat = cubiceos_wilson_k(comp, measured(150.0_c_double, 80.0_c_double), measured(1.0e5_c_double, 0.0_c_double), a, detail)
    call expect(stat == CUBICEOS_OK, "near-limit call succeeds")
    call expect(cubiceos_note_kind(a%note) == CUBICEOS_NOTE_NEAR_LIMIT, "near_limit note")
    call expect(cubiceos_note_input(a%note) == 4, "note names the temperature")
    call expect(len(cubiceos_note_text(a%note)) > 0, "note text")
    ! The correlation matrix has to be square of the input count.
    stat = cubiceos_wilson_k(comp, measured(150.0_c_double, 0.1_c_double), measured(1.0e5_c_double, 1.0_c_double), a, &
        corr=reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [2, 2]))
    call expect(stat == CUBICEOS_INVALID_INPUT, "wrong correlation shape")
  end subroutine errors_and_notes

end program uncertain
