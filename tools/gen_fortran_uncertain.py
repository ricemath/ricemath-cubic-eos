"""Generate the measured (uncertain) Fortran procedures of fortran/src/ricemath_cubiceos.f90.

The generated text sits between marker lines in that module: types and generic interfaces
(plus the bindings of the C _propagate functions) before `contains`, the procedures before
`end module`. Run `python3 -I tools/gen_fortran_uncertain.py` to write, `--check` to compare.
"""

import sys
from pathlib import Path

TARGET = Path("fortran/src/ricemath_cubiceos.f90")
SPEC_BEGIN = "! BEGIN GENERATED UNCERTAIN SPEC (tools/gen_fortran_uncertain.py)"
SPEC_END = "! END GENERATED UNCERTAIN SPEC"
BODY_BEGIN = "! BEGIN GENERATED UNCERTAIN PROCEDURES (tools/gen_fortran_uncertain.py)"
BODY_END = "! END GENERATED UNCERTAIN PROCEDURES"

# name, exact arguments before the reals, the component flag, the real inputs, phase, outputs.
# "pre" lists the leading exact arguments in plain order; "post" the exact ones after the reals.
PROCEDURES = [
    ("m_factor", ["family"], False, ["omega"], [], 1),
    ("alpha", ["family"], False, ["omega", "tr"], [], 1),
    ("pure_a", ["family"], True, ["t"], [], 1),
    ("pure_da_dt", ["family"], True, ["t"], [], 1),
    ("pure_b", ["family"], True, [], [], 1),
    ("wilson_k", [], True, ["t", "p"], [], 1),
    ("wilson_ln_k", [], True, ["t", "p"], [], 1),
    ("wilson_pressure", [], True, ["t"], [], 1),
    ("ln_phi_shift", [], False, ["c", "t", "p"], [], 1),
    ("z_roots", ["family"], False, ["a", "b"], [], 3),
    ("z_phase", ["family"], False, ["a", "b"], ["phase"], 1),
    ("alpha_derivs", ["form", "f1", "f2", "f3"], False, ["tc", "t"], [], 3),
    ("pure_a_derivs", ["family", "form", "f1", "f2", "f3"], True, ["t"], [], 3),
    ("pressure_alpha", ["family", "form", "f1", "f2", "f3"], True, ["t", "v"], [], 1),
    ("z_alpha", ["family", "form", "f1", "f2", "f3"], True, ["t", "p"], ["phase"], 1),
    ("ln_phi_alpha", ["family", "form", "f1", "f2", "f3"], True, ["t", "p"], ["phase"], 2),
    ("saturation_pressure", ["family"], True, ["t"], [], 1),
    ("saturation_z", ["family"], True, ["t"], [], 2),
    ("saturation_temperature", ["family"], True, ["p"], [], 1),
]

KINDS = [("", "c_double", "double"), ("_f32", "c_float", "f32")]


def exact_decl(arg: str, real: str) -> str:
    if arg in ("family", "form", "phase"):
        return f"integer(c_int32_t), intent(in) :: {arg}"
    return f"real({real}), intent(in) :: {arg}"


def mtype(suffix: str) -> str:
    return f"rm_cubiceos_measured{suffix}"


def comp_type(suffix: str) -> str:
    return f"rm_cubiceos_component{suffix}_u"


def out_type(suffix: str) -> str:
    return f"rm_cubiceos_measured_out{suffix}"


def inputs(comp: bool, reals: list[str]) -> list[str]:
    return (["comp%tc", "comp%pc", "comp%omega"] if comp else []) + reals


def spec_text() -> list[str]:
    lines = [SPEC_BEGIN]
    for suffix, real, _ in KINDS:
        lines += [
            f"  type, bind(c), public :: {mtype(suffix)}",
            f"    real({real}) :: value",
            f"    real({real}) :: std_dev",
            f"  end type {mtype(suffix)}",
            f"  type, bind(c), public :: {comp_type(suffix)}",
            f"    type({mtype(suffix)}) :: tc",
            f"    type({mtype(suffix)}) :: pc",
            f"    type({mtype(suffix)}) :: omega",
            f"  end type {comp_type(suffix)}",
            f"  type, public :: {out_type(suffix)}",
            f"    real({real}) :: value = 0",
            f"    real({real}) :: std_dev = 0",
            "    integer(c_int32_t) :: note = 0",
            f"    real({real}), allocatable :: gradient(:)",
            f"  end type {out_type(suffix)}",
        ]
    lines += [
        "  integer(c_int32_t), parameter, public :: CUBICEOS_BAD_STD_DEV = 7",
        "  integer(c_int32_t), parameter, public :: CUBICEOS_BAD_CORRELATION = 8",
        "  integer(c_int32_t), parameter, public :: CUBICEOS_UNAVAILABLE = 9",
        "  integer(c_int32_t), parameter, public :: CUBICEOS_NOTE_NEAR_LIMIT = 1",
        "  integer(c_int32_t), parameter, public :: CUBICEOS_NOTE_UNAVAILABLE = 2",
        "  public :: cubiceos_exact, cubiceos_exact_f32, cubiceos_note_text",
        "  public :: cubiceos_note_kind, cubiceos_note_input",
    ]
    for name, *_ in PROCEDURES:
        for suffix, _, _ in KINDS:
            full = f"cubiceos_{name}{suffix}"
            lines += [
                f"  interface {full}",
                f"    module procedure {full}, {full}_u",
                f"  end interface {full}",
            ]
    lines += ["  interface"]
    for name, pre, comp, reals, post, nout in PROCEDURES:
        for suffix, real, _ in KINDS:
            args = ["value", "std_dev", "corr", "out_value", "out_std_dev", "out_grad", "out_note", "detail"]
            cname = f"c_cubiceos_{name}{suffix}_propagate"
            # The C order is: family, form, f1..f3, phase, then the arrays.
            allargs = pre + post + args
            lines += [
                f"    function {cname}({', '.join(allargs)}) &",
                f'        bind(c, name="rm_cubiceos_{name}{suffix}_propagate") result(stat)',
                "      import",
            ]
            for a in pre + post:
                if a in ("family", "form", "phase"):
                    lines.append(f"      integer(c_int32_t), value :: {a}")
                else:
                    lines.append(f"      real({real}), value :: {a}")
            lines += [
                f"      real({real}), intent(in) :: value(*)",
                f"      real({real}), intent(in) :: std_dev(*)",
                "      type(c_ptr), value :: corr",
                f"      real({real}), intent(inout) :: out_value(*)",
                f"      real({real}), intent(inout) :: out_std_dev(*)",
                f"      real({real}), intent(inout) :: out_grad(*)",
                "      integer(c_int32_t), intent(inout) :: out_note(*)",
                "      type(rm_cubiceos_error_detail), intent(inout), optional :: detail",
                "      integer(c_int32_t) :: stat",
                f"    end function {cname}",
            ]
    lines += [
        "    function c_cubiceos_note_text(note) bind(c, name=\"rm_cubiceos_note_text\") result(text)",
        "      import",
        "      integer(c_int32_t), value :: note",
        "      type(c_ptr) :: text",
        "    end function c_cubiceos_note_text",
        "  end interface",
        SPEC_END,
    ]
    return lines


def procedure(name: str, pre, comp: bool, reals, post, nout: int, suffix: str, real: str) -> list[str]:
    specific = f"cubiceos_{name}{suffix}_u"
    ins = inputs(comp, reals)
    n = len(ins)
    plain_args = pre + (["comp"] if comp else []) + reals + post
    # Plain order puts the phase after the reals; the C order is exact arguments, then phase.
    dummies = plain_args + ["out", "detail", "corr"]
    lines = [f"  function {specific}({', '.join(dummies)}) result(stat)"]
    for a in pre + post:
        lines.append("    " + exact_decl(a, real))
    if comp:
        lines.append(f"    type({comp_type(suffix)}), intent(in) :: comp")
    for r in reals:
        lines.append(f"    type({mtype(suffix)}), intent(in) :: {r}")
    if nout == 1:
        lines.append(f"    type({out_type(suffix)}), intent(inout) :: out")
    else:
        lines.append(f"    type({out_type(suffix)}), intent(inout) :: out(:)")
    lines += [
        "    type(rm_cubiceos_error_detail), intent(inout), optional :: detail",
        f"    real({real}), intent(in), optional :: corr(:, :)",
        "    integer(c_int32_t) :: stat",
        f"    real({real}) :: value({n}), std_dev({n}), out_value({nout}), out_std_dev({nout})",
        f"    real({real}), target :: flat({n * n}), out_grad({nout * n})",
        f"    integer(c_int32_t) :: out_note({nout})",
        "    integer :: i, j",
        "",
        f"    value = [{', '.join(x + '%value' for x in ins)}]",
        f"    std_dev = [{', '.join(x + '%std_dev' for x in ins)}]",
        "    stat = CUBICEOS_INVALID_INPUT",
    ]
    if nout > 1:
        lines += [f"    if (size(out) < {nout}) then", "      return", "    end if"]
    cargs = pre + post + ["value", "std_dev"]
    cname = f"c_cubiceos_{name}{suffix}_propagate"
    tail = "out_value, out_std_dev, out_grad, out_note, detail"
    lines += [
        "    if (present(corr)) then",
        f"      if (size(corr, 1) /= {n} .or. size(corr, 2) /= {n}) then",
        "        return",
        "      end if",
        f"      do i = 1, {n}",
        f"        do j = 1, {n}",
        f"          flat((i - 1) * {n} + j) = corr(i, j)",
        "        end do",
        "      end do",
        f"      stat = {cname}({', '.join(cargs)}, c_loc(flat), &",
        f"          {tail})",
        "    else",
        f"      stat = {cname}({', '.join(cargs)}, c_null_ptr, &",
        f"          {tail})",
        "    end if",
        "    if (stat /= CUBICEOS_OK) then",
        "      return",
        "    end if",
    ]
    for k in range(1, nout + 1):
        target = "out" if nout == 1 else f"out({k})"
        lines.append(f"    call fill_out{suffix}({k}, {n}, out_value, out_std_dev, out_grad, out_note, {target})")
    lines += [f"  end function {specific}", ""]
    return lines


def body_text() -> list[str]:
    lines = [BODY_BEGIN, ""]
    for suffix, real, _ in KINDS:
        lines += [
            f"  function cubiceos_exact{suffix}(value) result(measured)",
            f"    real({real}), intent(in) :: value",
            f"    type({mtype(suffix)}) :: measured",
            f"    measured = {mtype(suffix)}(value, 0.0_{real})",
            f"  end function cubiceos_exact{suffix}",
            "",
            f"  subroutine fill_out{suffix}(k, n, out_value, out_std_dev, out_grad, out_note, o)",
            "    integer, intent(in) :: k, n",
            f"    real({real}), intent(in) :: out_value(*), out_std_dev(*), out_grad(*)",
            "    integer(c_int32_t), intent(in) :: out_note(*)",
            f"    type({out_type(suffix)}), intent(inout) :: o",
            "    o%value = out_value(k)",
            "    o%std_dev = out_std_dev(k)",
            "    o%note = out_note(k)",
            "    if (allocated(o%gradient)) deallocate (o%gradient)",
            "    allocate (o%gradient(n))",
            "    o%gradient = out_grad((k - 1) * n + 1:k * n)",
            f"  end subroutine fill_out{suffix}",
            "",
        ]
    lines += [
        "  function cubiceos_note_text(note) result(text)",
        "    integer(c_int32_t), intent(in) :: note",
        "    character(len=:), allocatable :: text",
        "    text = from_c(c_cubiceos_note_text(note))",
        "  end function cubiceos_note_text",
        "",
        "  pure function cubiceos_note_kind(note) result(kind)",
        "    integer(c_int32_t), intent(in) :: note",
        "    integer(c_int32_t) :: kind",
        "    kind = iand(note, 255_c_int32_t)",
        "  end function cubiceos_note_kind",
        "",
        "  !> One-based input position that a note names, 0 for no input.",
        "  pure function cubiceos_note_input(note) result(position)",
        "    integer(c_int32_t), intent(in) :: note",
        "    integer(c_int32_t) :: position",
        "    position = note / 256_c_int32_t",
        "  end function cubiceos_note_input",
        "",
    ]
    for proc in PROCEDURES:
        for suffix, real, _ in KINDS:
            lines += procedure(*proc, suffix, real)
    lines.append(BODY_END)
    return lines


def splice(text: str, begin: str, end: str, anchor: str, block: list[str]) -> str:
    lines = text.split("\n")
    if begin in lines:
        i, j = lines.index(begin), lines.index(end)
        lines[i : j + 1] = block
    else:
        k = lines.index(anchor)
        lines[k:k] = block
    return "\n".join(lines)


def generate(text: str) -> str:
    text = splice(text, SPEC_BEGIN, SPEC_END, "contains", spec_text())
    return splice(text, BODY_BEGIN, BODY_END, "end module ricemath_cubiceos", body_text())


def main() -> int:
    if sys.argv[1:] not in ([], ["--check"]):
        print("usage: python3 -I tools/gen_fortran_uncertain.py [--check]", file=sys.stderr)
        return 2
    current = TARGET.read_text()
    wanted = generate(current)
    if sys.argv[1:]:
        if wanted != current:
            print(f"{TARGET} is out of date: run python3 -I tools/gen_fortran_uncertain.py", file=sys.stderr)
            return 1
        return 0
    TARGET.write_text(wanted)
    return 0


if __name__ == "__main__":
    sys.exit(main())
