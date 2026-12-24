"""Generate the COBOL uncertainty copybooks cobol/copy/RMUNCERT.cpy and cobol/copy/RMUNCERTP.cpy.

RMUNCERT.cpy holds the data items (copy it in WORKING-STORAGE). RMUNCERTP.cpy holds one paragraph
per scoped function, named RM-<NAME>-U, that calls the C _propagate function with arrays passed
by reference. Run `python3 -I tools/gen_cobol_uncertain.py` to write, `--check` to compare.
"""

import sys
from pathlib import Path

DATA = Path("cobol/copy/RMUNCERT.cpy")
PROC = Path("cobol/copy/RMUNCERTP.cpy")

# name, leading exact arguments, component flag, real inputs, phase flag, outputs.
PROCEDURES = [
    ("m_factor", ["family"], False, ["omega"], False, 1),
    ("alpha", ["family"], False, ["omega", "tr"], False, 1),
    ("pure_a", ["family"], True, ["t"], False, 1),
    ("pure_da_dt", ["family"], True, ["t"], False, 1),
    ("pure_b", ["family"], True, [], False, 1),
    ("wilson_k", [], True, ["t", "p"], False, 1),
    ("wilson_ln_k", [], True, ["t", "p"], False, 1),
    ("wilson_pressure", [], True, ["t"], False, 1),
    ("ln_phi_shift", [], False, ["c", "t", "p"], False, 1),
    ("z_roots", ["family"], False, ["a", "b"], False, 3),
    ("z_phase", ["family"], False, ["a", "b"], True, 1),
    ("alpha_derivs", ["form", "f1", "f2", "f3"], False, ["tc", "t"], False, 3),
    ("pure_a_derivs", ["family", "form", "f1", "f2", "f3"], True, ["t"], False, 3),
    ("pressure_alpha", ["family", "form", "f1", "f2", "f3"], True, ["t", "v"], False, 1),
    ("z_alpha", ["family", "form", "f1", "f2", "f3"], True, ["t", "p"], True, 1),
    ("ln_phi_alpha", ["family", "form", "f1", "f2", "f3"], True, ["t", "p"], True, 2),
    ("saturation_pressure", ["family"], True, ["t"], False, 1),
    ("saturation_z", ["family"], True, ["t"], False, 2),
    ("saturation_temperature", ["family"], True, ["p"], False, 1),
]

DATA_TEXT = """\
      *> Data items of the -U (measured) calls. Copy at WORKING-STORAGE level.
      *> Fill RMU-VALUE and RMU-SD in plain input order (a component is Tc, Pc, omega first),
      *> set RMU-NIN, then PERFORM RM-<NAME>-U from RMUNCERTP.cpy. RMU-CORR holds the
      *> correlation, row-major NIN x NIN; set RMU-CORR-ON to 1 to use it (0: identity).
      *> Results: RMU-OUT-VALUE, RMU-OUT-SD, RMU-GRAD (row-major, outputs x inputs), RMU-NOTE.
      *> RMU-STAT is the C status. RM-ERROR-DETAIL (RMSTRUCT.cpy) names std_dev on status 7.
       78  RMU-BAD-STD-DEV              VALUE 7.
       78  RMU-BAD-CORRELATION          VALUE 8.
       78  RMU-UNAVAILABLE              VALUE 9.
       78  RMU-NOTE-NEAR-LIMIT          VALUE 1.
       78  RMU-NOTE-UNAVAILABLE         VALUE 2.
       01  RMU-NIN                      BINARY-LONG VALUE 0.
       01  RMU-VALUE                    COMP-2 OCCURS 8 TIMES.
       01  RMU-SD                       COMP-2 OCCURS 8 TIMES.
       01  RMU-CORR                     COMP-2 OCCURS 64 TIMES.
       01  RMU-CORR-ON                  BINARY-LONG VALUE 0.
       01  RMU-CORR-PTR                 USAGE POINTER.
       01  RMU-OUT-VALUE                COMP-2 OCCURS 3 TIMES.
       01  RMU-OUT-SD                   COMP-2 OCCURS 3 TIMES.
       01  RMU-GRAD                     COMP-2 OCCURS 24 TIMES.
       01  RMU-NOTE                     BINARY-LONG OCCURS 3 TIMES.
       01  RMU-FAMILY                   BINARY-LONG VALUE 0.
       01  RMU-FORM                     BINARY-LONG VALUE 0.
       01  RMU-F1                       COMP-2 VALUE 0.
       01  RMU-F2                       COMP-2 VALUE 0.
       01  RMU-F3                       COMP-2 VALUE 0.
       01  RMU-PHASE                    BINARY-LONG VALUE 0.
       01  RMU-STAT                     BINARY-LONG VALUE 0.
       01  RMU-NOTE-IN                  BINARY-LONG VALUE 0.
       01  RMU-NOTE-KIND                BINARY-LONG VALUE 0.
       01  RMU-NOTE-INPUT               BINARY-LONG VALUE 0.
       01  RMU-NOTE-PTR                 USAGE POINTER.
       01  RMU-NOTE-RAW                 PIC X(128) BASED.
       01  RMU-NOTE-LINE                PIC X(128).
"""


def paragraph(spec: tuple) -> list[str]:
    """Lines of one RM-<NAME>-U paragraph."""
    name, pre, comp, reals, phase, nout = spec
    para = "RM-" + name.upper().replace("_", "-") + "-U"
    args = []
    for a in pre:
        args.append(f"BY VALUE RMU-{a.upper()}")
    if phase:
        args.append("BY VALUE RMU-PHASE")
    args += [
        "BY REFERENCE RMU-VALUE(1)",
        "BY REFERENCE RMU-SD(1)",
        "BY VALUE RMU-CORR-PTR",
        "BY REFERENCE RMU-OUT-VALUE(1)",
        "BY REFERENCE RMU-OUT-SD(1)",
        "BY REFERENCE RMU-GRAD(1)",
        "BY REFERENCE RMU-NOTE(1)",
        "BY REFERENCE RM-ERROR-DETAIL",
    ]
    nin = (3 if comp else 0) + len(reals)
    lines = [
        f"      *> {name}: {nin} inputs, {nout} output(s). Call: rm_cubiceos_{name}_propagate.",
        f"       {para}.",
        f"           MOVE {nin} TO RMU-NIN",
        "           SET RMU-CORR-PTR TO NULL",
        "           IF RMU-CORR-ON = 1",
        "               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)",
        "           END-IF",
        f'           CALL "rm_cubiceos_{name}_propagate" USING',
    ]
    lines += [f"               {a}" for a in args]
    lines += ["               RETURNING RMU-STAT", f"           .", ""]
    return lines


def proc_text() -> str:
    """Text of the paragraph copybook."""
    lines = [
        "      *> Paragraphs RM-<NAME>-U of the measured calls. Copy in the PROCEDURE DIVISION,",
        "      *> after the last paragraph that falls through. Data items: RMUNCERT.cpy.",
    ]
    for spec in PROCEDURES:
        lines += paragraph(spec)
    lines += [
        "      *> Text, kind and input position (1-based, 0 for none) of a note code in RMU-NOTE-IN.",
        "       RM-NOTE-TEXT-U.",
        '           CALL "rm_cubiceos_note_text" USING BY VALUE RMU-NOTE-IN',
        "               RETURNING RMU-NOTE-PTR",
        "           SET ADDRESS OF RMU-NOTE-RAW TO RMU-NOTE-PTR",
        "           MOVE SPACES TO RMU-NOTE-LINE",
        '           UNSTRING RMU-NOTE-RAW DELIMITED BY X"00" INTO RMU-NOTE-LINE',
        "           COMPUTE RMU-NOTE-KIND = FUNCTION MOD(RMU-NOTE-IN, 256)",
        "           COMPUTE RMU-NOTE-INPUT = RMU-NOTE-IN / 256",
        "           .",
        "",
    ]
    return "\n".join(lines)


def main() -> int:
    """Write or check the copybooks."""
    wanted = {DATA: DATA_TEXT, PROC: proc_text()}
    bad = 0
    for path, text in wanted.items():
        if "--check" in sys.argv:
            if not path.exists() or path.read_text() != text:
                print(f"{path} differs")
                bad = 1
        else:
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main())
