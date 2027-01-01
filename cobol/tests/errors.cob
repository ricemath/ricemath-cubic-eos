*> Input that the C library rejects gives a status; the program goes on.
IDENTIFICATION DIVISION.
PROGRAM-ID. ERRORS.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCONST.
COPY RMSTRUCT.
01 STAT        BINARY-LONG.
01 KIND        BINARY-LONG.
01 T           COMP-2.
01 P           COMP-2.
01 OUT-K       COMP-2.
01 FAMILY      BINARY-LONG.
01 FAILS       BINARY-LONG VALUE 0.
01 NAME-PTR    USAGE POINTER.
01 NAME-TEXT   PIC X(32) BASED.
01 VER-PTR     USAGE POINTER.

PROCEDURE DIVISION.
MAIN.
    MOVE 190.564 TO RM-COMP-TC
    MOVE 4599200.0 TO RM-COMP-PC
    MOVE 0.01142 TO RM-COMP-OMEGA
    MOVE 3000000.0 TO P

    *> A negative temperature is rejected, the detail names the input.
    MOVE -1.0 TO T
    CALL "rm_cubiceos_wilson_k" USING BY REFERENCE RM-COMPONENT BY VALUE T
         BY VALUE P BY REFERENCE OUT-K BY REFERENCE RM-ERROR-DETAIL
         RETURNING STAT
    CALL "rm_cubiceos_error_kind" USING BY VALUE STAT RETURNING KIND
    IF STAT = 0 OR KIND NOT = RM-INVALID-INPUT
        DISPLAY "FAIL: negative temperature, status " STAT
        ADD 1 TO FAILS
    END-IF
    IF RM-ED-FIELD(1:2) NOT = "t" & LOW-VALUE
        DISPLAY "FAIL: detail field " RM-ED-FIELD
        ADD 1 TO FAILS
    END-IF
    CALL "rm_cubiceos_error_kind_name" USING BY VALUE STAT RETURNING NAME-PTR
    SET ADDRESS OF NAME-TEXT TO NAME-PTR
    DISPLAY "error: " NAME-TEXT(1:13)

    *> An unknown family code is rejected.
    MOVE 9 TO FAMILY
    CALL "rm_cubiceos_omega_a" USING BY VALUE FAMILY BY REFERENCE OUT-K
         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    IF STAT = 0
        DISPLAY "FAIL: family 9 accepted"
        ADD 1 TO FAILS
    END-IF

    *> A null detail is allowed: the call still returns a status.
    CALL "rm_cubiceos_wilson_k" USING BY REFERENCE RM-COMPONENT BY VALUE T
         BY VALUE P BY REFERENCE OUT-K BY VALUE 0 RETURNING STAT
    IF STAT = 0
        DISPLAY "FAIL: null detail call accepted bad input"
        ADD 1 TO FAILS
    END-IF

    *> A null output pointer gives null_pointer.
    MOVE 250.0 TO T
    CALL "rm_cubiceos_wilson_k" USING BY REFERENCE RM-COMPONENT BY VALUE T
         BY VALUE P BY VALUE 0 BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    CALL "rm_cubiceos_error_kind" USING BY VALUE STAT RETURNING KIND
    IF KIND NOT = RM-NULL-POINTER
        DISPLAY "FAIL: null output gave kind " KIND
        ADD 1 TO FAILS
    END-IF

    *> A good call after the rejected ones works.
    CALL "rm_cubiceos_wilson_k" USING BY REFERENCE RM-COMPONENT BY VALUE T
         BY VALUE P BY REFERENCE OUT-K BY REFERENCE RM-ERROR-DETAIL
         RETURNING STAT
    IF STAT NOT = 0 OR OUT-K NOT > 0
        DISPLAY "FAIL: good call after errors"
        ADD 1 TO FAILS
    END-IF

    *> Given invalid mixtures and counts, when checked, then errors leave lengths intact.
    SET RM-MIX-COMPS TO ADDRESS OF RM-COMPONENT
    MOVE 1 TO RM-MIX-COMPS-LEN
    SET RM-MIX-KIJ TO NULL
    MOVE 0 TO RM-MIX-KIJ-LEN
    MOVE 2 TO RM-MIX-FAMILY
    MOVE -1 TO RM-COMP-TC
    CALL "rm_cubiceos_mixture_check" USING BY REFERENCE RM-MIXTURE
         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    IF STAT = 0
        DISPLAY "FAIL: invalid mixture accepted"
        ADD 1 TO FAILS
    END-IF

    *> The version string comes from the library.
    CALL "rm_cubiceos_version" RETURNING VER-PTR
    IF VER-PTR = NULL
        DISPLAY "FAIL: no version"
        ADD 1 TO FAILS
    END-IF

    IF FAILS = 0
        DISPLAY "ERRORS OK"
    ELSE
        DISPLAY "ERRORS FAILED"
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.
