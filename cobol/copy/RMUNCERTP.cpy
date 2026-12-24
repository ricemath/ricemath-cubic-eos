      *> Paragraphs RM-<NAME>-U of the measured calls. Copy in the PROCEDURE DIVISION,
      *> after the last paragraph that falls through. Data items: RMUNCERT.cpy.
      *> m_factor: 1 inputs, 1 output(s). Call: rm_cubiceos_m_factor_propagate.
       RM-M-FACTOR-U.
           MOVE 1 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_m_factor_propagate" USING
               BY VALUE RMU-FAMILY
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> alpha: 2 inputs, 1 output(s). Call: rm_cubiceos_alpha_propagate.
       RM-ALPHA-U.
           MOVE 2 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_alpha_propagate" USING
               BY VALUE RMU-FAMILY
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> pure_a: 4 inputs, 1 output(s). Call: rm_cubiceos_pure_a_propagate.
       RM-PURE-A-U.
           MOVE 4 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_pure_a_propagate" USING
               BY VALUE RMU-FAMILY
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> pure_da_dt: 4 inputs, 1 output(s). Call: rm_cubiceos_pure_da_dt_propagate.
       RM-PURE-DA-DT-U.
           MOVE 4 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_pure_da_dt_propagate" USING
               BY VALUE RMU-FAMILY
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> pure_b: 3 inputs, 1 output(s). Call: rm_cubiceos_pure_b_propagate.
       RM-PURE-B-U.
           MOVE 3 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_pure_b_propagate" USING
               BY VALUE RMU-FAMILY
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> wilson_k: 5 inputs, 1 output(s). Call: rm_cubiceos_wilson_k_propagate.
       RM-WILSON-K-U.
           MOVE 5 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_wilson_k_propagate" USING
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> wilson_ln_k: 5 inputs, 1 output(s). Call: rm_cubiceos_wilson_ln_k_propagate.
       RM-WILSON-LN-K-U.
           MOVE 5 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_wilson_ln_k_propagate" USING
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> wilson_pressure: 4 inputs, 1 output(s). Call: rm_cubiceos_wilson_pressure_propagate.
       RM-WILSON-PRESSURE-U.
           MOVE 4 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_wilson_pressure_propagate" USING
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> ln_phi_shift: 3 inputs, 1 output(s). Call: rm_cubiceos_ln_phi_shift_propagate.
       RM-LN-PHI-SHIFT-U.
           MOVE 3 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_ln_phi_shift_propagate" USING
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> z_roots: 2 inputs, 3 output(s). Call: rm_cubiceos_z_roots_propagate.
       RM-Z-ROOTS-U.
           MOVE 2 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_z_roots_propagate" USING
               BY VALUE RMU-FAMILY
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> z_phase: 2 inputs, 1 output(s). Call: rm_cubiceos_z_phase_propagate.
       RM-Z-PHASE-U.
           MOVE 2 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_z_phase_propagate" USING
               BY VALUE RMU-FAMILY
               BY VALUE RMU-PHASE
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> alpha_derivs: 2 inputs, 3 output(s). Call: rm_cubiceos_alpha_derivs_propagate.
       RM-ALPHA-DERIVS-U.
           MOVE 2 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_alpha_derivs_propagate" USING
               BY VALUE RMU-FORM
               BY VALUE RMU-F1
               BY VALUE RMU-F2
               BY VALUE RMU-F3
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> pure_a_derivs: 4 inputs, 3 output(s). Call: rm_cubiceos_pure_a_derivs_propagate.
       RM-PURE-A-DERIVS-U.
           MOVE 4 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_pure_a_derivs_propagate" USING
               BY VALUE RMU-FAMILY
               BY VALUE RMU-FORM
               BY VALUE RMU-F1
               BY VALUE RMU-F2
               BY VALUE RMU-F3
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> pressure_alpha: 5 inputs, 1 output(s). Call: rm_cubiceos_pressure_alpha_propagate.
       RM-PRESSURE-ALPHA-U.
           MOVE 5 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_pressure_alpha_propagate" USING
               BY VALUE RMU-FAMILY
               BY VALUE RMU-FORM
               BY VALUE RMU-F1
               BY VALUE RMU-F2
               BY VALUE RMU-F3
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> z_alpha: 5 inputs, 1 output(s). Call: rm_cubiceos_z_alpha_propagate.
       RM-Z-ALPHA-U.
           MOVE 5 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_z_alpha_propagate" USING
               BY VALUE RMU-FAMILY
               BY VALUE RMU-FORM
               BY VALUE RMU-F1
               BY VALUE RMU-F2
               BY VALUE RMU-F3
               BY VALUE RMU-PHASE
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> ln_phi_alpha: 5 inputs, 2 output(s). Call: rm_cubiceos_ln_phi_alpha_propagate.
       RM-LN-PHI-ALPHA-U.
           MOVE 5 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_ln_phi_alpha_propagate" USING
               BY VALUE RMU-FAMILY
               BY VALUE RMU-FORM
               BY VALUE RMU-F1
               BY VALUE RMU-F2
               BY VALUE RMU-F3
               BY VALUE RMU-PHASE
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> saturation_pressure: 4 inputs, 1 output(s). Call: rm_cubiceos_saturation_pressure_propagate.
       RM-SATURATION-PRESSURE-U.
           MOVE 4 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_saturation_pressure_propagate" USING
               BY VALUE RMU-FAMILY
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> saturation_z: 4 inputs, 2 output(s). Call: rm_cubiceos_saturation_z_propagate.
       RM-SATURATION-Z-U.
           MOVE 4 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_saturation_z_propagate" USING
               BY VALUE RMU-FAMILY
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> saturation_temperature: 4 inputs, 1 output(s). Call: rm_cubiceos_saturation_temperature_propagate.
       RM-SATURATION-TEMPERATURE-U.
           MOVE 4 TO RMU-NIN
           SET RMU-CORR-PTR TO NULL
           IF RMU-CORR-ON = 1
               SET RMU-CORR-PTR TO ADDRESS OF RMU-CORR(1)
           END-IF
           CALL "rm_cubiceos_saturation_temperature_propagate" USING
               BY VALUE RMU-FAMILY
               BY REFERENCE RMU-VALUE(1)
               BY REFERENCE RMU-SD(1)
               BY VALUE RMU-CORR-PTR
               BY REFERENCE RMU-OUT-VALUE(1)
               BY REFERENCE RMU-OUT-SD(1)
               BY REFERENCE RMU-GRAD(1)
               BY REFERENCE RMU-NOTE(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING RMU-STAT
           .

      *> Text, kind and input position (1-based, 0 for none) of a note code in RMU-NOTE-IN.
       RM-NOTE-TEXT-U.
           CALL "rm_cubiceos_note_text" USING BY VALUE RMU-NOTE-IN
               RETURNING RMU-NOTE-PTR
           SET ADDRESS OF RMU-NOTE-RAW TO RMU-NOTE-PTR
           MOVE SPACES TO RMU-NOTE-LINE
           UNSTRING RMU-NOTE-RAW DELIMITED BY X"00" INTO RMU-NOTE-LINE
           COMPUTE RMU-NOTE-KIND = FUNCTION MOD(RMU-NOTE-IN, 256)
           COMPUTE RMU-NOTE-INPUT = RMU-NOTE-IN / 256
           .
