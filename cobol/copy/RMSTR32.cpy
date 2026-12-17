      *> Structs of capi/include/ricemath_cubiceos.h, single form (COMP-1).
       01  RM-COMPONENT-F32.
           05  RM-COMP32-TC             COMP-1.
           05  RM-COMP32-PC             COMP-1.
           05  RM-COMP32-OMEGA          COMP-1.
       01  RM-MIX-PARAMS-F32.
           05  RM-MP32-A                COMP-1.
           05  RM-MP32-B                COMP-1.
           05  RM-MP32-DA-DT            COMP-1.
       01  RM-REDUCED-VALUES-F32.
           05  RM-RV32-A                COMP-1.
           05  RM-RV32-B                COMP-1.
       01  RM-ROOTS-F32.
           05  RM-ROOTS32-COUNT         BINARY-C-LONG UNSIGNED.
           05  RM-ROOTS32-Z             COMP-1 OCCURS 3 TIMES.
