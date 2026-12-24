*> Measured (-U) calls: paired with the plain calls, with notes, errors and a jump.
IDENTIFICATION DIVISION.
PROGRAM-ID. UNCERTAIN.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCONST.
COPY RMSTRUCT.
COPY RMUNCERT.
01 PLAIN-K         COMP-2.
01 PLAIN-T         COMP-2 VALUE 152.4512.
01 PLAIN-P         COMP-2 VALUE 100000.0.
01 STAT            BINARY-LONG.
01 KIND            BINARY-LONG.
01 WHICH           BINARY-LONG.
01 I               BINARY-LONG.
01 TEXT-LEN        BINARY-LONG.
PROCEDURE DIVISION.
MAIN.
    *> Plain call and measured call with all inputs exact: same value, zero deviation.
    MOVE 190.564 TO RM-COMP-TC
    MOVE 4599200.0 TO RM-COMP-PC
    MOVE 0.01142 TO RM-COMP-OMEGA
    CALL "rm_cubiceos_wilson_k" USING BY REFERENCE RM-COMPONENT
         BY VALUE PLAIN-T BY VALUE PLAIN-P BY REFERENCE PLAIN-K
         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    PERFORM LOAD-WILSON-EXACT
    PERFORM RM-WILSON-K-U
    IF RMU-STAT = 0 AND RMU-OUT-VALUE(1) = PLAIN-K AND RMU-OUT-SD(1) = 0
        DISPLAY "same_value TRUE"
    ELSE
        DISPLAY "same_value FALSE"
    END-IF

    *> Independent deviations.
    PERFORM LOAD-WILSON-EXACT
    MOVE 0.5 TO RMU-SD(4)
    MOVE 1000.0 TO RMU-SD(5)
    MOVE 1.0 TO RMU-SD(1)
    PERFORM RM-WILSON-K-U
    PERFORM SHOW-RESULT

    *> Correlated temperature and pressure (correlation 0.5), identity elsewhere.
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 25
        MOVE 0 TO RMU-CORR(I)
    END-PERFORM
    PERFORM VARYING I FROM 0 BY 1 UNTIL I > 4
        MOVE 1 TO RMU-CORR(I * 5 + I + 1)
    END-PERFORM
    MOVE 0.5 TO RMU-CORR(19)
    MOVE 0.5 TO RMU-CORR(24)
    MOVE 1 TO RMU-CORR-ON
    PERFORM RM-WILSON-K-U
    DISPLAY "correlated"
    PERFORM SHOW-RESULT
    MOVE 0 TO RMU-CORR-ON

    *> Invalid deviations: the detail names std_dev.
    MOVE -1.0 TO RMU-SD(4)
    PERFORM RM-WILSON-K-U
    PERFORM SHOW-STATUS
    MOVE 0.5 TO RMU-SD(4)

    *> Invalid nominal input (negative temperature): the core reason is kept.
    MOVE -1.0 TO RMU-VALUE(4)
    PERFORM RM-WILSON-K-U
    PERFORM SHOW-STATUS

    *> Near a limit: omega is within two deviations of the range end. Success with a note.
    PERFORM LOAD-WILSON-EXACT
    MOVE 2.9 TO RMU-VALUE(3)
    MOVE 0.1 TO RMU-SD(3)
    PERFORM RM-WILSON-K-U
    DISPLAY "edge"
    PERFORM SHOW-RESULT

    *> A jump inside the uncertainty: no output remains, status 9.
    MOVE RM-FAMILY-PR78 TO RMU-FAMILY
    MOVE 0.491 TO RMU-VALUE(1)
    MOVE 0.01 TO RMU-SD(1)
    PERFORM RM-M-FACTOR-U
    DISPLAY "jump"
    PERFORM SHOW-STATUS
    *> A large deviation: a corner. Success, near_limit, u + s.
    MOVE 0.5 TO RMU-SD(1)
    PERFORM RM-M-FACTOR-U
    DISPLAY "corner"
    PERFORM SHOW-RESULT
    STOP RUN.

LOAD-WILSON-EXACT.
    MOVE 5 TO RMU-NIN
    MOVE RM-COMP-TC TO RMU-VALUE(1)
    MOVE RM-COMP-PC TO RMU-VALUE(2)
    MOVE RM-COMP-OMEGA TO RMU-VALUE(3)
    MOVE 152.4512 TO RMU-VALUE(4)
    MOVE 100000.0 TO RMU-VALUE(5)
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 5
        MOVE 0 TO RMU-SD(I)
    END-PERFORM
    MOVE 0 TO RMU-CORR-ON.

SHOW-STATUS.
    COMPUTE KIND = FUNCTION MOD(RMU-STAT, 256)
    COMPUTE WHICH = RMU-STAT / 256
    DISPLAY "status " KIND " input " WHICH " field " FUNCTION TRIM(RM-ED-FIELD)
        " reason " FUNCTION TRIM(RM-ED-REASON).

SHOW-RESULT.
    IF RMU-STAT NOT = 0
        PERFORM SHOW-STATUS
    ELSE
        DISPLAY "value " RMU-OUT-VALUE(1) " std_dev " RMU-OUT-SD(1)
        PERFORM VARYING I FROM 1 BY 1 UNTIL I > RMU-NIN
            DISPLAY "gradient " I " " RMU-GRAD(I)
        END-PERFORM
        MOVE RMU-NOTE(1) TO RMU-NOTE-IN
        PERFORM RM-NOTE-TEXT-U
        DISPLAY "note " RMU-NOTE-KIND " input " RMU-NOTE-INPUT " "
            FUNCTION TRIM(RMU-NOTE-LINE)
    END-IF.

COPY RMUNCERTP.
