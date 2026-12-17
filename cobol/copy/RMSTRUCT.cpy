      *> Structs of capi/include/ricemath_cubiceos.h, double form (COMP-2).
      *> Copy at level 01 of WORKING-STORAGE; the names start with RM-.
       01  RM-COMPONENT.
           05  RM-COMP-TC               COMP-2.
           05  RM-COMP-PC               COMP-2.
           05  RM-COMP-OMEGA            COMP-2.
       01  RM-MIXTURE.
           05  RM-MIX-COMPS             USAGE POINTER.
           05  RM-MIX-COMPS-LEN         BINARY-C-LONG UNSIGNED.
           05  RM-MIX-KIJ               USAGE POINTER.
           05  RM-MIX-KIJ-LEN           BINARY-C-LONG UNSIGNED.
           05  RM-MIX-FAMILY            BINARY-LONG.
           05  FILLER                   BINARY-LONG.
       01  RM-MIX-PARAMS.
           05  RM-MP-A                  COMP-2.
           05  RM-MP-B                  COMP-2.
           05  RM-MP-DA-DT              COMP-2.
       01  RM-REDUCED-VALUES.
           05  RM-RV-A                  COMP-2.
           05  RM-RV-B                  COMP-2.
       01  RM-ROOTS.
           05  RM-ROOTS-COUNT           BINARY-C-LONG UNSIGNED.
           05  RM-ROOTS-Z               COMP-2 OCCURS 3 TIMES.
       01  RM-FLASH.
           05  RM-FLASH-V               COMP-2.
           05  RM-FLASH-Z-LIQUID        COMP-2.
           05  RM-FLASH-Z-VAPOR         COMP-2.
           05  RM-FLASH-PHASE           BINARY-LONG.
           05  RM-FLASH-ITERATIONS      BINARY-LONG UNSIGNED.
       01  RM-ERROR-DETAIL.
           05  RM-ED-CODE               BINARY-LONG.
           05  RM-ED-SET                BINARY-LONG UNSIGNED.
           05  RM-ED-EXPECTED           BINARY-DOUBLE UNSIGNED.
           05  RM-ED-FOUND              BINARY-DOUBLE UNSIGNED.
           05  RM-ED-INDEX              BINARY-DOUBLE UNSIGNED.
           05  RM-ED-EXPECTED-VALUE     COMP-2.
           05  RM-ED-FOUND-VALUE        COMP-2.
           05  RM-ED-FIELD              PIC X(32).
           05  RM-ED-REASON             PIC X(128).
