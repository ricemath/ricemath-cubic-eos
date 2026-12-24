*> Replays the reference rows of tests/data/ and tests/fixtures/values.tsv (folder = argument 1, read in place) through
*> bubble_pressure, dew_pressure, mixture_d2a_dt2, mixture_params, phase_compositions, residual_enthalpy,
*> residual_entropy, residual_gibbs, stability_test, tangent_plane_distance, wilson_bubble_pressure,
*> wilson_bubble_temperature, wilson_dew_pressure, wilson_dew_temperature, wilson_flash and wilson_vapor_fraction.
*> The bound of each row is the bound of the Rust test. A row with an error is called with the invalid input.
IDENTIFICATION DIVISION.
PROGRAM-ID. FUNCTIONS.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCONST.
COPY RMSTRUCT.
01 FOLDER-ARG      PIC X(480).
01 FOLDER-Z        PIC X(513).
01 NROWS           BINARY-LONG.
01 ROW-NO          BINARY-LONG.
01 FCOL             BINARY-LONG.
01 CNT             BINARY-LONG.
01 STAT            BINARY-LONG.
01 KIND            BINARY-LONG.
01 ERRC            BINARY-LONG.
01 FAILS           BINARY-LONG VALUE 0.
01 CHECKED         BINARY-LONG VALUE 0.
01 ERRORS-SEEN     BINARY-LONG VALUE 0.
01 FNID            BINARY-LONG.
01 I               BINARY-LONG.
01 J               BINARY-LONG.
01 LISTMAX         BINARY-LONG VALUE 8.
01 CASE-CODE       BINARY-LONG.
01 FAMILY          BINARY-LONG.
01 IDX             BINARY-LONG.
01 NC              BINARY-C-LONG UNSIGNED.
01 WLEN            BINARY-C-LONG UNSIGNED.
01 OLEN            BINARY-C-LONG UNSIGNED.
01 KLEN            BINARY-C-LONG UNSIGNED.
01 LABEL-TEXT      PIC X(32).
01 EPS             COMP-2 VALUE 2.220446049250313E-16.
01 NUMV            COMP-2.
01 GOT             COMP-2.
01 WANT            COMP-2.
01 BND             COMP-2.
01 DIFF            COMP-2.
01 SCALE-V         COMP-2.
01 KFAC            COMP-2.
01 T               COMP-2.
01 P               COMP-2.
01 ZZ              COMP-2.
01 VV              COMP-2.
01 TM              COMP-2.
01 OUT1            COMP-2.
01 A-TABLE.
   05 A            COMP-2 OCCURS 8 TIMES.
01 CV-TABLE.
   05 CV           COMP-2 OCCURS 128 TIMES.
*> Components in the layout of rm_cubiceos_component: tc, pc, omega.
01 COMP-TABLE.
   05 CT-F         COMP-2 OCCURS 24 TIMES.
01 KIJ-TABLE.
   05 KIJ-F        COMP-2 OCCURS 64 TIMES.
01 X-TABLE.
   05 XS           COMP-2 OCCURS 8 TIMES.
01 W-TABLE.
   05 WS           COMP-2 OCCURS 8 TIMES.
01 K-TABLE.
   05 KS           COMP-2 OCCURS 8 TIMES.
01 WORK-TABLE.
   05 WORKV        COMP-2 OCCURS 64 TIMES.
01 OA-TABLE.
   05 OA           COMP-2 OCCURS 8 TIMES.
01 XA-TABLE.
   05 XA           COMP-2 OCCURS 8 TIMES.
01 YA-TABLE.
   05 YA           COMP-2 OCCURS 8 TIMES.
01 KA-TABLE.
   05 KA           COMP-2 OCCURS 8 TIMES.
01 REF-X.
   05 RX           COMP-2 OCCURS 8 TIMES.
01 REF-Y.
   05 RY           COMP-2 OCCURS 8 TIMES.
01 REF-K.
   05 RK           COMP-2 OCCURS 8 TIMES.

PROCEDURE DIVISION.
MAIN.
    ACCEPT FOLDER-ARG FROM ARGUMENT-VALUE
    STRING FUNCTION TRIM(FOLDER-ARG) X"00" DELIMITED BY SIZE INTO FOLDER-Z
    CALL "rmfn_dir" USING BY REFERENCE FOLDER-Z
    PERFORM REPLAY-VALUES
    PERFORM REPLAY-D2A
    PERFORM REPLAY-MIX-SATURATION
    PERFORM REPLAY-STABILITY
    PERFORM REPLAY-WILSON-SATURATION
    PERFORM REPLAY-WILSON-FLASH
    DISPLAY "function rows " CHECKED ", errors " ERRORS-SEEN ", failures " FAILS
    IF FAILS NOT = 0 OR CHECKED = 0 OR ERRORS-SEEN = 0
        DISPLAY "FUNCTIONS FAILED"
        MOVE 1 TO RETURN-CODE
    ELSE
        DISPLAY "FUNCTIONS OK"
    END-IF
    STOP RUN.

*> One number of the row ROW-NO, column FCOL, into NUMV (0 when the field has no number).
GETN.
    MOVE 0.0 TO NUMV
    CALL "rmfn_num" USING BY REFERENCE ROW-NO BY REFERENCE FCOL BY REFERENCE NUMV RETURNING CNT.

GETERR.
    CALL "rmfn_err" USING BY REFERENCE ROW-NO BY REFERENCE FCOL RETURNING ERRC.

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
        MOVE CV(I + 97) TO KS(I)
    END-PERFORM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 64
        MOVE 0.0 TO WORKV(I)
    END-PERFORM
    COMPUTE WLEN = 6 * NC
    SET RM-MIX-COMPS TO ADDRESS OF COMP-TABLE
    MOVE NC TO RM-MIX-COMPS-LEN
    MOVE FAMILY TO RM-MIX-FAMILY
    IF CV(107) = 0
        SET RM-MIX-KIJ TO NULL
        MOVE 0 TO RM-MIX-KIJ-LEN
    ELSE
        SET RM-MIX-KIJ TO ADDRESS OF KIJ-TABLE
        MOVE NC TO RM-MIX-KIJ-LEN
        COMPUTE RM-MIX-KIJ-LEN = NC * NC
    END-IF.

*> Compares GOT with WANT at the bound BND.
CHECK-VALUE.
    ADD 1 TO CHECKED
    COMPUTE DIFF = FUNCTION ABS(GOT - WANT)
    IF DIFF <= BND
        CONTINUE
    ELSE
        ADD 1 TO FAILS
        DISPLAY "FAIL: " FUNCTION TRIM(LABEL-TEXT) " row " ROW-NO " got " GOT " want " WANT
    END-IF.

*> The status STAT of a call with an invalid input: it must be an error of the kind of the row (ERRC).
CHECK-ERROR.
    ADD 1 TO CHECKED
    ADD 1 TO ERRORS-SEEN
    CALL "rm_cubiceos_error_kind" USING BY VALUE STAT RETURNING KIND
    IF STAT = 0 OR (ERRC = 20 AND KIND NOT = RM-NO-VALUE)
        OR (ERRC NOT = 20 AND KIND NOT = RM-INVALID-INPUT)
        ADD 1 TO FAILS
        DISPLAY "FAIL: error not found " FUNCTION TRIM(LABEL-TEXT) " row " ROW-NO " status " STAT
    END-IF.

*> The check of a status 0 where the row has a value.
CHECK-OK.
    IF STAT NOT = 0
        ADD 1 TO FAILS
        ADD 1 TO CHECKED
        DISPLAY "FAIL: status " STAT " " FUNCTION TRIM(LABEL-TEXT) " row " ROW-NO
    END-IF.

*> tests/fixtures/values.tsv: arguments a1 to a7 in columns 1 to 7, error 8, o 9, scale 10, k 11.
REPLAY-VALUES.
    PERFORM VARYING FNID FROM 1 BY 1 UNTIL FNID > 5
        EVALUATE FNID
            WHEN 1
                MOVE "mixture_params" TO LABEL-TEXT
                CALL "rmfn_load" USING BY REFERENCE Z"../fixtures/values.tsv" BY REFERENCE Z"mixture_params"
                     RETURNING NROWS
            WHEN 2
                MOVE "residual_enthalpy" TO LABEL-TEXT
                CALL "rmfn_load" USING BY REFERENCE Z"../fixtures/values.tsv" BY REFERENCE Z"residual_enthalpy"
                     RETURNING NROWS
            WHEN 3
                MOVE "residual_entropy" TO LABEL-TEXT
                CALL "rmfn_load" USING BY REFERENCE Z"../fixtures/values.tsv" BY REFERENCE Z"residual_entropy"
                     RETURNING NROWS
            WHEN 4
                MOVE "residual_gibbs" TO LABEL-TEXT
                CALL "rmfn_load" USING BY REFERENCE Z"../fixtures/values.tsv" BY REFERENCE Z"residual_gibbs"
                     RETURNING NROWS
            WHEN OTHER
                MOVE "phase_compositions" TO LABEL-TEXT
                CALL "rmfn_load" USING BY REFERENCE Z"../fixtures/values.tsv" BY REFERENCE Z"phase_compositions"
                     RETURNING NROWS
        END-EVALUATE
        IF NROWS < 1
            DISPLAY "FAIL: no rows of " LABEL-TEXT
            ADD 1 TO FAILS
        END-IF
        PERFORM VARYING ROW-NO FROM 1 BY 1 UNTIL ROW-NO > NROWS
            PERFORM VARYING FCOL FROM 1 BY 1 UNTIL FCOL > 7
                PERFORM GETN
                MOVE NUMV TO A(FCOL)
            END-PERFORM
            MOVE 8 TO FCOL
            PERFORM GETERR
            MOVE 9 TO FCOL
            PERFORM GETN
            MOVE NUMV TO WANT
            MOVE 10 TO FCOL
            PERFORM GETN
            MOVE NUMV TO SCALE-V
            MOVE 11 TO FCOL
            PERFORM GETN
            MOVE NUMV TO KFAC
            COMPUTE BND = KFAC * EPS * SCALE-V
            PERFORM VALUES-ROW
        END-PERFORM
    END-PERFORM.

VALUES-ROW.
    IF FNID = 5
        COMPUTE CASE-CODE = A(1)
        MOVE 0 TO FAMILY
    ELSE
        COMPUTE FAMILY = A(1)
        COMPUTE CASE-CODE = A(2)
    END-IF
    PERFORM LOAD-CASE
    EVALUATE FNID
        WHEN 1
            MOVE A(3) TO T
            CALL "rm_cubiceos_mixture_params" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
                 BY VALUE NC BY VALUE T BY REFERENCE WORKV(1) BY VALUE WLEN BY REFERENCE RM-MIX-PARAMS
                 BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
            COMPUTE IDX = A(4)
            EVALUATE TRUE
                WHEN IDX = 0 MOVE RM-MP-A TO GOT
                WHEN IDX = 1 MOVE RM-MP-B TO GOT
                WHEN IDX = 2 MOVE RM-MP-DA-DT TO GOT
                WHEN OTHER COMPUTE J = 2 * NC + IDX - 2
                    MOVE WORKV(J) TO GOT
            END-EVALUATE
        WHEN 2 THRU 4
            MOVE A(3) TO T
            MOVE A(4) TO P
            MOVE A(5) TO ZZ
            EVALUATE FNID
                WHEN 2
                    CALL "rm_cubiceos_residual_enthalpy" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
                         BY VALUE NC BY VALUE T BY VALUE P BY VALUE ZZ BY REFERENCE GOT
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                WHEN 3
                    CALL "rm_cubiceos_residual_entropy" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
                         BY VALUE NC BY VALUE T BY VALUE P BY VALUE ZZ BY REFERENCE GOT
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                WHEN OTHER
                    CALL "rm_cubiceos_residual_gibbs" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
                         BY VALUE NC BY VALUE T BY VALUE P BY VALUE ZZ BY REFERENCE GOT
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
            END-EVALUATE
        WHEN OTHER
            MOVE A(2) TO VV
            COMPUTE KLEN = CV(106)
            CALL "rm_cubiceos_phase_compositions" USING BY REFERENCE XS(1) BY VALUE NC
                 BY REFERENCE KS(1) BY VALUE KLEN BY VALUE VV BY REFERENCE XA(1) BY REFERENCE YA(1)
                 BY VALUE NC BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
            COMPUTE IDX = A(3)
            IF IDX < NC
                MOVE XA(IDX + 1) TO GOT
            ELSE
                MOVE YA(IDX - NC + 1) TO GOT
            END-IF
    END-EVALUATE
    IF ERRC NOT = 0
        PERFORM CHECK-ERROR
    ELSE
        PERFORM CHECK-OK
        IF STAT = 0
            PERFORM CHECK-VALUE
        END-IF
    END-IF.

*> tests/data/mixing_d2a.tsv: family 1, case 2, t 3, o 4, scale 5, k 6.
REPLAY-D2A.
    MOVE "mixture_d2a_dt2" TO LABEL-TEXT
    CALL "rmfn_load" USING BY REFERENCE Z"mixing_d2a.tsv" BY REFERENCE Z"mixture_d2a_dt2" RETURNING NROWS
    IF NROWS < 1
        DISPLAY "FAIL: no rows of mixture_d2a_dt2"
        ADD 1 TO FAILS
    END-IF
    PERFORM VARYING ROW-NO FROM 1 BY 1 UNTIL ROW-NO > NROWS
        PERFORM VARYING FCOL FROM 1 BY 1 UNTIL FCOL > 6
            PERFORM GETN
            MOVE NUMV TO A(FCOL)
        END-PERFORM
        MOVE 4 TO FCOL
        PERFORM GETERR
        COMPUTE FAMILY = A(1)
        COMPUTE CASE-CODE = A(2)
        PERFORM LOAD-CASE
        MOVE A(3) TO T
        MOVE A(4) TO WANT
        COMPUTE BND = A(6) * EPS * A(5)
        CALL "rm_cubiceos_mixture_d2a_dt2" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
             BY VALUE NC BY VALUE T BY REFERENCE WORKV(1) BY VALUE WLEN BY REFERENCE GOT
             BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
        IF ERRC NOT = 0
            PERFORM CHECK-ERROR
        ELSE
            PERFORM CHECK-OK
            IF STAT = 0
                PERFORM CHECK-VALUE
            END-IF
        END-IF
    END-PERFORM
    PERFORM D2A-INVALID.

*> A temperature of zero and a short work array are invalid.
D2A-INVALID.
    MOVE 2 TO FAMILY
    MOVE 2 TO CASE-CODE
    PERFORM LOAD-CASE
    MOVE 0.0 TO T
    MOVE 0 TO ROW-NO
    MOVE 0 TO ERRC
    CALL "rm_cubiceos_mixture_d2a_dt2" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
         BY VALUE NC BY VALUE T BY REFERENCE WORKV(1) BY VALUE WLEN BY REFERENCE GOT
         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    PERFORM CHECK-ERROR
    MOVE 300.0 TO T
    MOVE 1 TO WLEN
    CALL "rm_cubiceos_mixture_d2a_dt2" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
         BY VALUE NC BY VALUE T BY REFERENCE WORKV(1) BY VALUE WLEN BY REFERENCE GOT
         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    PERFORM CHECK-ERROR.

*> tests/data/mix_saturation.tsv: family 1, case 2, t 3, error 4, o 5 (pressure, then the other phase), k 6.
REPLAY-MIX-SATURATION.
    PERFORM VARYING FNID FROM 1 BY 1 UNTIL FNID > 2
        IF FNID = 1
            MOVE "bubble_pressure" TO LABEL-TEXT
            CALL "rmfn_load" USING BY REFERENCE Z"mix_saturation.tsv" BY REFERENCE Z"bubble_pressure"
                 RETURNING NROWS
        ELSE
            MOVE "dew_pressure" TO LABEL-TEXT
            CALL "rmfn_load" USING BY REFERENCE Z"mix_saturation.tsv" BY REFERENCE Z"dew_pressure"
                 RETURNING NROWS
        END-IF
        IF NROWS < 1
            DISPLAY "FAIL: no rows of " LABEL-TEXT
            ADD 1 TO FAILS
        END-IF
        PERFORM VARYING ROW-NO FROM 1 BY 1 UNTIL ROW-NO > NROWS
            PERFORM VARYING FCOL FROM 1 BY 1 UNTIL FCOL > 3
                PERFORM GETN
                MOVE NUMV TO A(FCOL)
            END-PERFORM
            MOVE 4 TO FCOL
            PERFORM GETERR
            MOVE 5 TO FCOL
            CALL "rmfn_list" USING BY REFERENCE ROW-NO BY REFERENCE FCOL BY REFERENCE OA(1) BY REFERENCE LISTMAX
                 RETURNING CNT
            MOVE 6 TO FCOL
            PERFORM GETN
            MOVE NUMV TO KFAC
            COMPUTE FAMILY = A(1)
            MOVE 3 TO CASE-CODE
            PERFORM LOAD-CASE
            PERFORM SATURATION-SUBSET
            MOVE A(3) TO T
            MOVE NC TO OLEN
            *> The invalid inputs of the Rust test: a negative feed, a zero temperature, a short y, no value at 1000 K.
            EVALUATE ERRC
                WHEN 7 MOVE -1.0 TO XS(1)
                WHEN 3 MOVE 0.0 TO T
                WHEN 8 COMPUTE OLEN = NC - 1
                WHEN 20 MOVE 1000.0 TO T
                WHEN OTHER CONTINUE
            END-EVALUATE
            IF ERRC = 5
                CONTINUE
            ELSE
                IF FNID = 1
                    CALL "rm_cubiceos_bubble_pressure" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
                         BY VALUE NC BY VALUE T BY REFERENCE YA(1) BY VALUE OLEN BY REFERENCE GOT
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                ELSE
                    CALL "rm_cubiceos_dew_pressure" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
                         BY VALUE NC BY VALUE T BY REFERENCE XA(1) BY VALUE OLEN BY REFERENCE GOT
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                END-IF
                IF ERRC NOT = 0
                    PERFORM CHECK-ERROR
                ELSE
                    PERFORM CHECK-OK
                    IF STAT = 0
                        MOVE OA(1) TO WANT
                        COMPUTE BND = KFAC * EPS * FUNCTION ABS(WANT)
                        PERFORM CHECK-VALUE
                    END-IF
                END-IF
            END-IF
        END-PERFORM
    END-PERFORM.

*> The saturation rows use case 3 with the components LO to HI of the pair A(2) (as tests/mix_saturation.rs), feed 1.
SATURATION-SUBSET.
    EVALUATE A(2)
        WHEN 0 MOVE 0 TO J
        WHEN 1 MOVE 1 TO J
        WHEN 2 MOVE 2 TO J
        WHEN OTHER MOVE 1 TO J
    END-EVALUATE
    IF A(2) = 3
        MOVE 3 TO NC
    ELSE
        MOVE 2 TO NC
    END-IF
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 * NC
        MOVE CT-F(3 * J + I) TO CT-F(I)
    END-PERFORM
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NC
        MOVE 1.0 TO XS(I)
    END-PERFORM
    MOVE NC TO RM-MIX-COMPS-LEN.

*> tests/data/stability.tsv: family 1, case 2, t 3, p 4, error 5, o 6, scale 7, k 8, x 9, w 10.
*> The trial of tangent_plane_distance is the feed in reverse order, as in tests/stability.rs.
REPLAY-STABILITY.
    PERFORM VARYING FNID FROM 1 BY 1 UNTIL FNID > 2
        IF FNID = 1
            MOVE "tangent_plane_distance" TO LABEL-TEXT
            CALL "rmfn_load" USING BY REFERENCE Z"stability.tsv" BY REFERENCE Z"tangent_plane_distance"
                 RETURNING NROWS
        ELSE
            MOVE "stability_test" TO LABEL-TEXT
            CALL "rmfn_load" USING BY REFERENCE Z"stability.tsv" BY REFERENCE Z"stability_test"
                 RETURNING NROWS
        END-IF
        IF NROWS < 1
            DISPLAY "FAIL: no rows of " LABEL-TEXT
            ADD 1 TO FAILS
        END-IF
        PERFORM VARYING ROW-NO FROM 1 BY 1 UNTIL ROW-NO > NROWS
            PERFORM VARYING FCOL FROM 1 BY 1 UNTIL FCOL > 4
                PERFORM GETN
                MOVE NUMV TO A(FCOL)
            END-PERFORM
            MOVE 5 TO FCOL
            PERFORM GETERR
            MOVE 6 TO FCOL
            PERFORM GETN
            MOVE NUMV TO WANT
            MOVE 7 TO FCOL
            PERFORM GETN
            MOVE NUMV TO SCALE-V
            MOVE 8 TO FCOL
            PERFORM GETN
            MOVE NUMV TO KFAC
            MOVE 10 TO FCOL
            CALL "rmfn_list" USING BY REFERENCE ROW-NO BY REFERENCE FCOL BY REFERENCE RX(1) BY REFERENCE LISTMAX
                 RETURNING CNT
            COMPUTE BND = KFAC * EPS * SCALE-V
            COMPUTE FAMILY = A(1)
            COMPUTE CASE-CODE = A(2)
            PERFORM LOAD-CASE
            MOVE A(3) TO T
            MOVE A(4) TO P
            MOVE NC TO OLEN
            PERFORM VARYING I FROM 1 BY 1 UNTIL I > NC
                COMPUTE J = NC - I + 1
                MOVE XS(J) TO WS(I)
            END-PERFORM
            EVALUATE ERRC
                WHEN 1 PERFORM VARYING I FROM 1 BY 1 UNTIL I > NC MOVE 0.0 TO XS(I) END-PERFORM
                WHEN 2 PERFORM VARYING I FROM 1 BY 1 UNTIL I > NC MOVE 0.0 TO WS(I) END-PERFORM
                WHEN 3 MOVE 0.0 TO T
                WHEN 4 MOVE 0.0 TO P
                WHEN 6 MOVE 0 TO OLEN
                WHEN OTHER CONTINUE
            END-EVALUATE
            *> The Rust call of a short work array has no argument in C (the library owns the work space).
            IF ERRC = 5 OR (ERRC = 6 AND FNID = 1)
                CONTINUE
            ELSE
                IF FNID = 1
                    CALL "rm_cubiceos_tangent_plane_distance" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
                         BY VALUE NC BY REFERENCE WS(1) BY VALUE NC BY VALUE T BY VALUE P BY REFERENCE GOT
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                ELSE
                    CALL "rm_cubiceos_stability_test" USING BY REFERENCE RM-MIXTURE BY REFERENCE XS(1)
                         BY VALUE NC BY VALUE T BY VALUE P BY REFERENCE OA(1) BY VALUE OLEN BY REFERENCE GOT
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                END-IF
                IF ERRC NOT = 0
                    PERFORM CHECK-ERROR
                ELSE
                    PERFORM CHECK-OK
                    IF STAT = 0
                        PERFORM CHECK-VALUE
                        IF FNID = 2
                            PERFORM CHECK-TRIAL
                        END-IF
                    END-IF
                END-IF
            END-IF
        END-PERFORM
    END-PERFORM.

*> The trial composition of stability_test: the reference list (1e-7), and its sum is 1.
CHECK-TRIAL.
    MOVE 0.0 TO ZZ
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > CNT
        MOVE RX(I) TO WANT
        MOVE OA(I) TO GOT
        MOVE 1.0E-7 TO BND
        PERFORM CHECK-VALUE
        ADD OA(I) TO ZZ
    END-PERFORM
    MOVE ZZ TO GOT
    MOVE 1.0 TO WANT
    MOVE 1.0E-6 TO BND
    PERFORM CHECK-VALUE.

*> tests/data/wilson_saturation.tsv: case 1, arg 2, error 3, o 4, scale 5, k 6.
REPLAY-WILSON-SATURATION.
    PERFORM VARYING FNID FROM 1 BY 1 UNTIL FNID > 4
        EVALUATE FNID
            WHEN 1
                MOVE "wilson_bubble_pressure" TO LABEL-TEXT
                CALL "rmfn_load" USING BY REFERENCE Z"wilson_saturation.tsv" BY REFERENCE Z"wilson_bubble_pressure"
                     RETURNING NROWS
            WHEN 2
                MOVE "wilson_dew_pressure" TO LABEL-TEXT
                CALL "rmfn_load" USING BY REFERENCE Z"wilson_saturation.tsv" BY REFERENCE Z"wilson_dew_pressure"
                     RETURNING NROWS
            WHEN 3
                MOVE "wilson_bubble_temperature" TO LABEL-TEXT
                CALL "rmfn_load" USING BY REFERENCE Z"wilson_saturation.tsv"
                     BY REFERENCE Z"wilson_bubble_temperature" RETURNING NROWS
            WHEN OTHER
                MOVE "wilson_dew_temperature" TO LABEL-TEXT
                CALL "rmfn_load" USING BY REFERENCE Z"wilson_saturation.tsv"
                     BY REFERENCE Z"wilson_dew_temperature" RETURNING NROWS
        END-EVALUATE
        IF NROWS < 1
            DISPLAY "FAIL: no rows of " LABEL-TEXT
            ADD 1 TO FAILS
        END-IF
        PERFORM VARYING ROW-NO FROM 1 BY 1 UNTIL ROW-NO > NROWS
            PERFORM VARYING FCOL FROM 1 BY 1 UNTIL FCOL > 2
                PERFORM GETN
                MOVE NUMV TO A(FCOL)
            END-PERFORM
            MOVE 3 TO FCOL
            PERFORM GETERR
            MOVE 4 TO FCOL
            PERFORM GETN
            MOVE NUMV TO WANT
            MOVE 6 TO FCOL
            PERFORM GETN
            MOVE NUMV TO KFAC
            COMPUTE BND = KFAC * EPS * FUNCTION ABS(WANT)
            MOVE 0 TO FAMILY
            COMPUTE CASE-CODE = A(1)
            PERFORM LOAD-CASE
            MOVE A(2) TO T
            EVALUATE FNID
                WHEN 1
                    CALL "rm_cubiceos_wilson_bubble_pressure" USING BY REFERENCE COMP-TABLE BY VALUE NC
                         BY REFERENCE XS(1) BY VALUE NC BY VALUE T BY REFERENCE GOT
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                WHEN 2
                    CALL "rm_cubiceos_wilson_dew_pressure" USING BY REFERENCE COMP-TABLE BY VALUE NC
                         BY REFERENCE XS(1) BY VALUE NC BY VALUE T BY REFERENCE GOT
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                WHEN 3
                    CALL "rm_cubiceos_wilson_bubble_temperature" USING BY REFERENCE COMP-TABLE BY VALUE NC
                         BY REFERENCE XS(1) BY VALUE NC BY VALUE T BY REFERENCE GOT
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
                WHEN OTHER
                    CALL "rm_cubiceos_wilson_dew_temperature" USING BY REFERENCE COMP-TABLE BY VALUE NC
                         BY REFERENCE XS(1) BY VALUE NC BY VALUE T BY REFERENCE GOT
                         BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
            END-EVALUATE
            IF ERRC NOT = 0
                PERFORM CHECK-ERROR
            ELSE
                PERFORM CHECK-OK
                IF STAT = 0
                    PERFORM CHECK-VALUE
                END-IF
            END-IF
        END-PERFORM
    END-PERFORM.

*> tests/data/wilson_flash.tsv: case 1, t 2, p 3, v 4, k 5, x 6, y 7 (the K, x and y lists).
REPLAY-WILSON-FLASH.
    PERFORM VARYING FNID FROM 1 BY 1 UNTIL FNID > 2
        IF FNID = 1
            MOVE "wilson_flash" TO LABEL-TEXT
            CALL "rmfn_load" USING BY REFERENCE Z"wilson_flash.tsv" BY REFERENCE Z"wilson_flash" RETURNING NROWS
        ELSE
            MOVE "wilson_vapor_fraction" TO LABEL-TEXT
            CALL "rmfn_load" USING BY REFERENCE Z"wilson_flash.tsv" BY REFERENCE Z"wilson_vapor_fraction"
                 RETURNING NROWS
        END-IF
        IF NROWS < 1
            DISPLAY "FAIL: no rows of " LABEL-TEXT
            ADD 1 TO FAILS
        END-IF
        PERFORM VARYING ROW-NO FROM 1 BY 1 UNTIL ROW-NO > NROWS
            PERFORM VARYING FCOL FROM 1 BY 1 UNTIL FCOL > 4
                PERFORM GETN
                MOVE NUMV TO A(FCOL)
            END-PERFORM
            MOVE 5 TO FCOL
            CALL "rmfn_list" USING BY REFERENCE ROW-NO BY REFERENCE FCOL BY REFERENCE RK(1) BY REFERENCE LISTMAX
                 RETURNING CNT
            MOVE 6 TO FCOL
            CALL "rmfn_list" USING BY REFERENCE ROW-NO BY REFERENCE FCOL BY REFERENCE RX(1) BY REFERENCE LISTMAX
                 RETURNING CNT
            MOVE 7 TO FCOL
            CALL "rmfn_list" USING BY REFERENCE ROW-NO BY REFERENCE FCOL BY REFERENCE RY(1) BY REFERENCE LISTMAX
                 RETURNING CNT
            MOVE 0 TO FAMILY
            COMPUTE CASE-CODE = A(1)
            PERFORM LOAD-CASE
            MOVE A(2) TO T
            MOVE A(3) TO P
            IF FNID = 1
                CALL "rm_cubiceos_wilson_flash" USING BY REFERENCE COMP-TABLE BY VALUE NC BY REFERENCE XS(1)
                     BY VALUE NC BY VALUE T BY VALUE P BY REFERENCE KA(1) BY REFERENCE XA(1) BY REFERENCE YA(1)
                     BY VALUE NC BY REFERENCE GOT BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
            ELSE
                CALL "rm_cubiceos_wilson_vapor_fraction" USING BY REFERENCE COMP-TABLE BY VALUE NC
                     BY REFERENCE XS(1) BY VALUE NC BY VALUE T BY VALUE P BY REFERENCE KA(1) BY VALUE NC
                     BY REFERENCE GOT BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
            END-IF
            *> A K list with all values on one side of 1 has no two-phase root: both functions refuse it.
            MOVE 0 TO I
            MOVE 0 TO J
            PERFORM VARYING FCOL FROM 1 BY 1 UNTIL FCOL > NC
                IF RK(FCOL) < 1.0 ADD 1 TO I END-IF
                IF RK(FCOL) > 1.0 ADD 1 TO J END-IF
            END-PERFORM
            IF I = 0 OR J = 0
                MOVE 9 TO ERRC
                PERFORM CHECK-ERROR
                MOVE 1 TO STAT
            ELSE
                PERFORM CHECK-OK
            END-IF
            IF STAT = 0
                MOVE A(4) TO WANT
                COMPUTE BND = 32.0 * EPS * FUNCTION MAX(FUNCTION ABS(WANT), 1.0)
                PERFORM CHECK-VALUE
                PERFORM VARYING I FROM 1 BY 1 UNTIL I > NC
                    MOVE KA(I) TO GOT
                    MOVE RK(I) TO WANT
                    COMPUTE BND = 64.0 * EPS * FUNCTION MAX(FUNCTION ABS(WANT), 1.0)
                    PERFORM CHECK-VALUE
                    IF FNID = 1
                        MOVE XA(I) TO GOT
                        MOVE RX(I) TO WANT
                        COMPUTE BND = 64.0 * EPS * FUNCTION MAX(FUNCTION ABS(WANT), 1.0)
                        PERFORM CHECK-VALUE
                        MOVE YA(I) TO GOT
                        MOVE RY(I) TO WANT
                        COMPUTE BND = 64.0 * EPS * FUNCTION MAX(FUNCTION ABS(WANT), 1.0)
                        PERFORM CHECK-VALUE
                    END-IF
                END-PERFORM
            END-IF
        END-PERFORM
    END-PERFORM
    PERFORM WILSON-INVALID.

*> A zero temperature is invalid input of both functions.
WILSON-INVALID.
    MOVE 0 TO FAMILY
    MOVE 2 TO CASE-CODE
    PERFORM LOAD-CASE
    MOVE 0.0 TO T
    MOVE 100000.0 TO P
    MOVE 0 TO ROW-NO
    MOVE 0 TO ERRC
    MOVE "wilson_flash" TO LABEL-TEXT
    CALL "rm_cubiceos_wilson_flash" USING BY REFERENCE COMP-TABLE BY VALUE NC BY REFERENCE XS(1)
         BY VALUE NC BY VALUE T BY VALUE P BY REFERENCE KA(1) BY REFERENCE XA(1) BY REFERENCE YA(1)
         BY VALUE NC BY REFERENCE GOT BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    PERFORM CHECK-ERROR
    MOVE "wilson_vapor_fraction" TO LABEL-TEXT
    CALL "rm_cubiceos_wilson_vapor_fraction" USING BY REFERENCE COMP-TABLE BY VALUE NC
         BY REFERENCE XS(1) BY VALUE NC BY VALUE T BY VALUE P BY REFERENCE KA(1) BY VALUE NC
         BY REFERENCE GOT BY REFERENCE RM-ERROR-DETAIL RETURNING STAT
    PERFORM CHECK-ERROR.
