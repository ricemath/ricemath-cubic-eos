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
