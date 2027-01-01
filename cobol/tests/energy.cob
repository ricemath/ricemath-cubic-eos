*> Replays tests/data/flash_energy.tsv, critical_replay.tsv and envelope.tsv (folder = argument 1, read in place)
*> through ph_flash, ps_flash, critical_point, critical_point_from, phase_envelope, phase_envelope_with_options and
*> full_phase_envelope, and calls each function with one invalid input. The bound of each row is the bound of the Rust test.
IDENTIFICATION DIVISION.
PROGRAM-ID. ENERGY.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCONST.
COPY RMSTRUCT.
01 FOLDER-ARG      PIC X(480).
01 FOLDER-Z        PIC X(513).
01 NROWS           BINARY-LONG.
01 ROW-NO          BINARY-LONG.
01 FCOL            BINARY-LONG.
01 CNT             BINARY-LONG.
01 STAT            BINARY-LONG.
01 KIND            BINARY-LONG.
01 FAILS           BINARY-LONG VALUE 0.
01 CHECKED         BINARY-LONG VALUE 0.
01 ERRORS-SEEN     BINARY-LONG VALUE 0.
01 FNID            BINARY-LONG.
01 I               BINARY-LONG.
01 IDX             BINARY-LONG.
01 LISTMAX         BINARY-LONG VALUE 8.
01 CASE-CODE       BINARY-LONG.
01 FAMILY          BINARY-LONG.
01 BRANCH          BINARY-LONG.
01 NC              BINARY-C-LONG UNSIGNED.
01 CLEN            BINARY-C-LONG UNSIGNED.
01 RLEN            BINARY-C-LONG UNSIGNED.
01 NPTS            BINARY-C-LONG UNSIGNED.
01 PLEN            BINARY-C-LONG UNSIGNED.
01 ILEN            BINARY-C-LONG UNSIGNED.
01 SIZES.
   05 SZ           BINARY-C-LONG UNSIGNED OCCURS 3 TIMES.
01 LABEL-TEXT      PIC X(32).
01 EPS             COMP-2 VALUE 2.220446049250313E-16.
01 NUMV            COMP-2.
01 GOT             COMP-2.
01 WANT            COMP-2.
01 BND             COMP-2.
01 REL             COMP-2.
01 ABSB            COMP-2.
01 T               COMP-2.
01 P               COMP-2.
01 TARGET          COMP-2.
01 TMIN            COMP-2.
01 TMAX            COMP-2.
01 TOUT            COMP-2.
01 STEP-V          COMP-2.
01 TG              COMP-2.
01 VG              COMP-2.
01 CV-TABLE.
   05 CV           COMP-2 OCCURS 128 TIMES.
01 COMP-TABLE.
   05 CT-F         COMP-2 OCCURS 24 TIMES.
01 KIJ-TABLE.
   05 KIJ-F        COMP-2 OCCURS 64 TIMES.
01 X-TABLE.
   05 XS           COMP-2 OCCURS 8 TIMES.
01 XA-TABLE.
   05 XA           COMP-2 OCCURS 8 TIMES.
01 YA-TABLE.
   05 YA           COMP-2 OCCURS 8 TIMES.
01 REF-X.
   05 RX           COMP-2 OCCURS 8 TIMES.
01 REF-Y.
   05 RY           COMP-2 OCCURS 8 TIMES.
01 COEF-TABLE.
   05 COEF         COMP-2 OCCURS 24 TIMES.
01 REF-TABLE.
   05 REFT         COMP-2 OCCURS 32 TIMES.
01 OUT-TABLE.
   05 OUTV         COMP-2 OCCURS 3 TIMES.
01 VALUES-TABLE.
   05 VALS         COMP-2 OCCURS 11 TIMES.
01 PT-TABLE.
   05 PT           COMP-2 OCCURS 3208 TIMES.
01 INC-TABLE.
   05 INC          COMP-2 OCCURS 1604 TIMES.
01 ORACLE-TABLE.
   05 OR-V         COMP-2 OCCURS 8 TIMES.

PROCEDURE DIVISION.
MAIN.
    ACCEPT FOLDER-ARG FROM ARGUMENT-VALUE
    STRING FUNCTION TRIM(FOLDER-ARG) X"00" DELIMITED BY SIZE INTO FOLDER-Z
    CALL "rmfn_dir" USING BY REFERENCE FOLDER-Z
    PERFORM REPLAY-FLASH
    PERFORM REPLAY-CRITICAL
    PERFORM REPLAY-ENVELOPE
    PERFORM INVALID-INPUTS
    DISPLAY "energy rows " CHECKED ", errors " ERRORS-SEEN ", failures " FAILS
    IF FAILS NOT = 0 OR CHECKED = 0 OR ERRORS-SEEN = 0
        DISPLAY "ENERGY FAILED"
        MOVE 1 TO RETURN-CODE
    ELSE
        DISPLAY "ENERGY OK"
    END-IF
    STOP RUN.

*> One number of the row ROW-NO, column FCOL, into NUMV.
GETN.
    MOVE 0.0 TO NUMV
    CALL "rmfn_num" USING BY REFERENCE ROW-NO BY REFERENCE FCOL BY REFERENCE NUMV RETURNING CNT.

*> The case CASE-CODE of tests/fixtures/cases.tsv, in the tables, and the mixture record (family in FAMILY).
LOAD-CASE.
    CALL "rmfn_case" USING BY REFERENCE CASE-CODE BY REFERENCE CV(1) RETURNING NC
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 24
        MOVE CV(I + 1) TO CT-F(I)
    END-PERFORM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 64
        MOVE CV(I + 25) TO KIJ-F(I)
    END-PERFORM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 8
        MOVE CV(I + 89) TO XS(I)
    END-PERFORM
    SET RM-MIX-COMPS TO ADDRESS OF COMP-TABLE
    MOVE NC TO RM-MIX-COMPS-LEN
    MOVE FAMILY TO RM-MIX-FAMILY
    IF CV(107) = 0
        SET RM-MIX-KIJ TO NULL
        MOVE 0 TO RM-MIX-KIJ-LEN
    ELSE
        SET RM-MIX-KIJ TO ADDRESS OF KIJ-TABLE
        COMPUTE RM-MIX-KIJ-LEN = NC * NC
    END-IF.

*> Compares GOT with WANT at the bound ABSB + REL * abs(WANT).
CHECK-VALUE.
    ADD 1 TO CHECKED
    COMPUTE BND = ABSB + REL * FUNCTION ABS(WANT)
    IF FUNCTION ABS(GOT - WANT) <= BND
        CONTINUE
    ELSE
        ADD 1 TO FAILS
        DISPLAY "FAIL: " FUNCTION TRIM(LABEL-TEXT) " row " ROW-NO " got " GOT " want " WANT
    END-IF.

*> The status STAT of a call with an invalid input: it must be an error of the kind invalid_input.
CHECK-ERROR.
    ADD 1 TO CHECKED
    ADD 1 TO ERRORS-SEEN
    CALL "rm_cubiceos_error_kind" USING BY VALUE STAT RETURNING KIND
    IF STAT = 0 OR KIND NOT = RM-INVALID-INPUT
        ADD 1 TO FAILS
        DISPLAY "FAIL: error not found " FUNCTION TRIM(LABEL-TEXT) " status " STAT
    END-IF.

CHECK-OK.
    IF STAT NOT = 0
        ADD 1 TO FAILS
        ADD 1 TO CHECKED
        DISPLAY "FAIL: status " STAT " " FUNCTION TRIM(LABEL-TEXT) " row " ROW-NO
    END-IF.

*> tests/data/flash_energy.tsv: family 1, case 2, t 4, p 5, target 6, v 8, z_liquid 9, z_vapor 10, x 11, y 12.
REPLAY-FLASH.
    MOVE 0.00000002 TO REL
    MOVE 0.00000001 TO ABSB
    PERFORM VARYING FNID FROM 1 BY 1 UNTIL FNID > 2
        IF FNID = 1
            MOVE "ph_flash" TO LABEL-TEXT
            CALL "rmfn_load" USING BY REFERENCE Z"flash_energy.tsv" BY REFERENCE Z"ph_flash" RETURNING NROWS
        ELSE
            MOVE "ps_flash" TO LABEL-TEXT
            CALL "rmfn_load" USING BY REFERENCE Z"flash_energy.tsv" BY REFERENCE Z"ps_flash" RETURNING NROWS
        END-IF
        IF NROWS < 1
            DISPLAY "FAIL: no rows of " LABEL-TEXT
            ADD 1 TO FAILS
        END-IF
        PERFORM VARYING ROW-NO FROM 1 BY 1 UNTIL ROW-NO > NROWS
            MOVE 1 TO FCOL
            PERFORM GETN
            COMPUTE FAMILY = NUMV
            MOVE 2 TO FCOL
            PERFORM GETN
            COMPUTE CASE-CODE = NUMV
            PERFORM LOAD-CASE
            PERFORM VARYING I FROM 1 BY 1 UNTIL I > NC
                COMPUTE COEF(3 * I - 2) = 30.0 + 5.0 * (I - 1)
                MOVE 0.01 TO COEF(3 * I - 1)
                MOVE 0.00001 TO COEF(3 * I)
                MOVE 300.0 TO REFT(4 * I - 3)
                MOVE 100000.0 TO REFT(4 * I - 2)
                COMPUTE REFT(4 * I - 1) = 100.0 * (I - 1)
                COMPUTE REFT(4 * I) = I - 1
            END-PERFORM
            COMPUTE CLEN = 3 * NC
            COMPUTE RLEN = 4 * NC
            MOVE 4 TO FCOL
            PERFORM GETN
            MOVE NUMV TO T
            COMPUTE TMIN = 0.95 * T
            COMPUTE TMAX = 1.05 * T
            MOVE 5 TO FCOL
            PERFORM GETN
            MOVE NUMV TO P
            MOVE 6 TO FCOL
            PERFORM GETN
            MOVE NUMV TO TARGET
            PERFORM CALL-FLASH
            PERFORM CHECK-OK
            IF STAT = 0
                MOVE TOUT TO GOT
                MOVE T TO WANT
                PERFORM CHECK-VALUE
                MOVE 8 TO FCOL
                PERFORM GETN
                MOVE RM-FLASH-V TO GOT
                MOVE NUMV TO WANT
                PERFORM CHECK-VALUE
                MOVE 9 TO FCOL
                PERFORM GETN
                MOVE RM-FLASH-Z-LIQUID TO GOT
                MOVE NUMV TO WANT
                PERFORM CHECK-VALUE
                MOVE 10 TO FCOL
                PERFORM GETN
                MOVE RM-FLASH-Z-VAPOR TO GOT
                MOVE NUMV TO WANT
                PERFORM CHECK-VALUE
                MOVE 11 TO FCOL
                CALL "rmfn_list" USING BY REFERENCE ROW-NO BY REFERENCE FCOL BY REFERENCE RX(1)
                     BY REFERENCE LISTMAX RETURNING CNT
                MOVE 12 TO FCOL
                CALL "rmfn_list" USING BY REFERENCE ROW-NO BY REFERENCE FCOL BY REFERENCE RY(1)
                     BY REFERENCE LISTMAX RETURNING CNT
                PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > NC
                    MOVE XA(IDX) TO GOT
                    MOVE RX(IDX) TO WANT
                    PERFORM CHECK-VALUE
                    MOVE YA(IDX) TO GOT
                    MOVE RY(IDX) TO WANT
                    PERFORM CHECK-VALUE
                END-PERFORM
            END-IF
        END-PERFORM
    END-PERFORM.

*> The flash of FNID with the values of the working storage; the status is in STAT.
CALL-FLASH.
    IF FNID = 1
        CALL "rm_cubiceos_ph_flash" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1) BY VALUE NC
             BY REFERENCE COEF(1) BY VALUE CLEN BY REFERENCE REFT(1) BY VALUE RLEN
             BY VALUE P BY VALUE TARGET BY VALUE TMIN BY VALUE TMAX
             BY REFERENCE XA(1) BY REFERENCE YA(1) BY VALUE NC BY REFERENCE TOUT
             BY REFERENCE RM-FLASH BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    ELSE
        CALL "rm_cubiceos_ps_flash" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1) BY VALUE NC
             BY REFERENCE COEF(1) BY VALUE CLEN BY REFERENCE REFT(1) BY VALUE RLEN
             BY VALUE P BY VALUE TARGET BY VALUE TMIN BY VALUE TMAX
             BY REFERENCE XA(1) BY REFERENCE YA(1) BY VALUE NC BY REFERENCE TOUT
             BY REFERENCE RM-FLASH BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    END-IF.

*> tests/data/critical_replay.tsv: family 1, case 2, t 3, p 4, v 5. Bound: 1e-5 relative.
REPLAY-CRITICAL.
    MOVE 0.00001 TO REL
    MOVE 0.0 TO ABSB
    PERFORM VARYING FNID FROM 1 BY 1 UNTIL FNID > 3
        EVALUATE FNID
            WHEN 1
                MOVE "critical_point" TO LABEL-TEXT
                CALL "rmfn_load" USING BY REFERENCE Z"critical_replay.tsv" BY REFERENCE Z"critical_point"
                     RETURNING NROWS
            WHEN 2
                MOVE "critical_point_from" TO LABEL-TEXT
                CALL "rmfn_load" USING BY REFERENCE Z"critical_replay.tsv" BY REFERENCE Z"critical_point_from"
                     RETURNING NROWS
            WHEN OTHER
                MOVE "full_phase_envelope" TO LABEL-TEXT
                CALL "rmfn_load" USING BY REFERENCE Z"critical_replay.tsv" BY REFERENCE Z"full_phase_envelope"
                     RETURNING NROWS
        END-EVALUATE
        IF NROWS < 1
            DISPLAY "FAIL: no rows of " LABEL-TEXT
            ADD 1 TO FAILS
        END-IF
        PERFORM VARYING ROW-NO FROM 1 BY 1 UNTIL ROW-NO > NROWS
            MOVE 1 TO FCOL
            PERFORM GETN
            COMPUTE FAMILY = NUMV
            MOVE 2 TO FCOL
            PERFORM GETN
            COMPUTE CASE-CODE = NUMV
            *> The full envelope starts at 250 K: the Rust test uses case 2 only.
            IF FNID < 3 OR CASE-CODE = 2
            PERFORM LOAD-CASE
            PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
                COMPUTE FCOL = I + 2
                PERFORM GETN
                MOVE NUMV TO OR-V(I)
            END-PERFORM
            EVALUATE FNID
                WHEN 1
                    CALL "rm_cubiceos_critical_point" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
                         BY VALUE NC BY REFERENCE OUTV(1) BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                WHEN 2
                    COMPUTE TG = 1.01 * OR-V(1)
                    COMPUTE VG = 1.01 * OR-V(3)
                    CALL "rm_cubiceos_critical_point_from" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
                         BY VALUE NC BY VALUE TG BY VALUE VG BY REFERENCE OUTV(1)
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                WHEN OTHER
                    MOVE 250.0 TO T
                    MOVE 0.03125 TO STEP-V
                    MOVE 400 TO NPTS
                    MOVE 3208 TO PLEN
                    MOVE 1604 TO ILEN
                    CALL "rm_cubiceos_full_phase_envelope" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
                         BY VALUE NC BY VALUE T BY VALUE STEP-V BY VALUE NPTS BY REFERENCE PT(1) BY VALUE PLEN
                         BY REFERENCE INC(1) BY VALUE ILEN BY REFERENCE SIZES BY REFERENCE VALS(1)
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
                        MOVE VALS(I) TO OUTV(I)
                    END-PERFORM
            END-EVALUATE
            PERFORM CHECK-OK
            IF STAT = 0
                PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3
                    MOVE OUTV(I) TO GOT
                    MOVE OR-V(I) TO WANT
                    PERFORM CHECK-VALUE
                END-PERFORM
            END-IF
            END-IF
        END-PERFORM
    END-PERFORM.

*> tests/data/envelope.tsv, rows of precision 64: family 1, branch 3, precision 4, index 5, oracle 7 (t, p, incipient).
REPLAY-ENVELOPE.
    MOVE 0.0 TO ABSB
    COMPUTE REL = 32768 * EPS
    MOVE 2 TO CASE-CODE
    PERFORM VARYING FNID FROM 1 BY 1 UNTIL FNID > 2
        IF FNID = 1
            MOVE "phase_envelope" TO LABEL-TEXT
            CALL "rmfn_load" USING BY REFERENCE Z"envelope.tsv" BY REFERENCE Z"phase_envelope" RETURNING NROWS
        ELSE
            MOVE "phase_envelope_with_options" TO LABEL-TEXT
            CALL "rmfn_load" USING BY REFERENCE Z"envelope.tsv" BY REFERENCE Z"phase_envelope_with_options"
                 RETURNING NROWS
        END-IF
        IF NROWS < 1
            DISPLAY "FAIL: no rows of " LABEL-TEXT
            ADD 1 TO FAILS
        END-IF
        PERFORM VARYING ROW-NO FROM 1 BY 1 UNTIL ROW-NO > NROWS
            MOVE 4 TO FCOL
            PERFORM GETN
            IF NUMV = 64
                MOVE 1 TO FCOL
                PERFORM GETN
                COMPUTE FAMILY = NUMV
                MOVE 3 TO FCOL
                PERFORM GETN
                COMPUTE BRANCH = NUMV
                PERFORM LOAD-CASE
                MOVE 180.0 TO T
                MOVE 0.03125 TO STEP-V
                MOVE 8 TO NPTS
                MOVE 32 TO PLEN
                COMPUTE ILEN = 8 * NC
                CALL "rm_cubiceos_mixture_check" USING BY REFERENCE RM-MIXTURE
                     BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                PERFORM CHECK-OK
                CALL "rm_cubiceos_phase_envelope_size" USING BY VALUE NC BY VALUE NPTS
                     BY REFERENCE SIZES BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                PERFORM CHECK-OK
                IF SIZES(1) NOT = PLEN OR SIZES(2) NOT = ILEN
                    DISPLAY "FAIL: envelope buffer lengths"
                    ADD 1 TO FAILS
                END-IF
                IF FNID = 1
                    CALL "rm_cubiceos_phase_envelope" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
                         BY VALUE NC BY VALUE T BY REFERENCE PT(1) BY VALUE PLEN
                         BY REFERENCE INC(1) BY VALUE ILEN BY REFERENCE SIZES
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                ELSE
                    CALL "rm_cubiceos_phase_envelope_with_options" USING BY REFERENCE RM-MIXTURE
                         BY REFERENCE XS(1) BY VALUE NC BY VALUE T BY VALUE BRANCH BY VALUE STEP-V
                         BY VALUE NPTS BY REFERENCE PT(1) BY VALUE PLEN
                         BY REFERENCE INC(1) BY VALUE ILEN BY REFERENCE SIZES
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                END-IF
                PERFORM CHECK-OK
                IF STAT = 0
                    MOVE 5 TO FCOL
                    PERFORM GETN
                    COMPUTE IDX = NUMV
                    MOVE 7 TO FCOL
                    CALL "rmfn_list" USING BY REFERENCE ROW-NO BY REFERENCE FCOL BY REFERENCE OR-V(1)
                         BY REFERENCE LISTMAX RETURNING CNT
                    MOVE PT(4 * IDX + 1) TO GOT
                    MOVE OR-V(1) TO WANT
                    PERFORM CHECK-VALUE
                    MOVE PT(4 * IDX + 2) TO GOT
                    MOVE OR-V(2) TO WANT
                    PERFORM CHECK-VALUE
                    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NC
                        MOVE INC(NC * IDX + I) TO GOT
                        MOVE OR-V(I + 2) TO WANT
                        PERFORM CHECK-VALUE
                    END-PERFORM
                END-IF
            END-IF
        END-PERFORM
    END-PERFORM.

*> One invalid input for each function: the status is invalid_input and the program goes on.
INVALID-INPUTS.
    MOVE 2 TO FAMILY
    MOVE 2 TO CASE-CODE
    PERFORM LOAD-CASE
    MOVE 3 TO CLEN
    MOVE 4 TO RLEN
    MOVE 30.0 TO COEF(1)
    MOVE 0.01 TO COEF(2)
    MOVE 0.00001 TO COEF(3)
    MOVE 300.0 TO REFT(1)
    MOVE 100000.0 TO REFT(2)
    MOVE 0.0 TO REFT(3)
    MOVE 0.0 TO REFT(4)
    MOVE -1.0 TO P
    MOVE 1.0 TO TARGET
    MOVE 250.0 TO TMIN
    MOVE 400.0 TO TMAX
    MOVE "ph_flash p" TO LABEL-TEXT
    MOVE 1 TO FNID
    PERFORM CALL-FLASH
    PERFORM CHECK-ERROR
    MOVE "ps_flash p" TO LABEL-TEXT
    MOVE 2 TO FNID
    PERFORM CALL-FLASH
    PERFORM CHECK-ERROR
    MOVE "critical_point z" TO LABEL-TEXT
    MOVE 0.0 TO XS(1)
    MOVE 0.0 TO XS(2)
    CALL "rm_cubiceos_critical_point" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
         BY VALUE NC BY REFERENCE OUTV(1) BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    PERFORM CHECK-ERROR
    MOVE 0.5 TO XS(1)
    MOVE 0.5 TO XS(2)
    MOVE "critical_point_from t" TO LABEL-TEXT
    MOVE -1.0 TO TG
    MOVE 0.0001 TO VG
    CALL "rm_cubiceos_critical_point_from" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
         BY VALUE NC BY VALUE TG BY VALUE VG BY REFERENCE OUTV(1) BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    PERFORM CHECK-ERROR
    MOVE "phase_envelope t" TO LABEL-TEXT
    MOVE -1.0 TO T
    MOVE 32 TO PLEN
    MOVE 16 TO ILEN
    CALL "rm_cubiceos_phase_envelope" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
         BY VALUE NC BY VALUE T BY REFERENCE PT(1) BY VALUE PLEN
         BY REFERENCE INC(1) BY VALUE ILEN BY REFERENCE SIZES
         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    PERFORM CHECK-ERROR
    MOVE "phase_envelope_with_options step" TO LABEL-TEXT
    MOVE 180.0 TO T
    MOVE 0.0 TO STEP-V
    MOVE 0 TO BRANCH
    MOVE 8 TO NPTS
    CALL "rm_cubiceos_phase_envelope_with_options" USING BY REFERENCE RM-MIXTURE
         BY REFERENCE XS(1) BY VALUE NC BY VALUE T BY VALUE BRANCH BY VALUE STEP-V
         BY VALUE NPTS BY REFERENCE PT(1) BY VALUE PLEN
         BY REFERENCE INC(1) BY VALUE ILEN BY REFERENCE SIZES
         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    PERFORM CHECK-ERROR
    MOVE "full_phase_envelope buffer" TO LABEL-TEXT
    MOVE 250.0 TO T
    MOVE 0.03125 TO STEP-V
    MOVE 400 TO NPTS
    CALL "rm_cubiceos_full_phase_envelope" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
         BY VALUE NC BY VALUE T BY VALUE STEP-V BY VALUE NPTS BY REFERENCE PT(1) BY VALUE PLEN
         BY REFERENCE INC(1) BY VALUE ILEN BY REFERENCE SIZES BY REFERENCE VALS(1)
         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    PERFORM CHECK-ERROR.
