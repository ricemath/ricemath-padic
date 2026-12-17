      * Divides 7 by 3 in the 5-adic numbers, then divides by zero.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMVALUE REPLACING LEADING ==RMV-== BY ==X-==.
       COPY RMVALUE REPLACING LEADING ==RMV-== BY ==Y-==.
       COPY RMVALUE REPLACING LEADING ==RMV-== BY ==Z-==.
       COPY RMINT128.
       COPY RMDETAIL.
       01 RC           USAGE BINARY-LONG SIGNED.
       01 PRIME        USAGE UNSIGNED-LONG VALUE 5.
       01 PREC         USAGE BINARY-LONG UNSIGNED VALUE 6.
       01 SHOW-VAL     PIC -(9)9.
       01 SHOW-UNIT    PIC 9(20).
       01 SHOW-PREC    PIC 9(10).
       PROCEDURE DIVISION.
           MOVE 7 TO RMI-LO
           MOVE 0 TO RMI-HI
           CALL "rm_padic_from_integer" USING BY VALUE PRIME
               BY REFERENCE RMI-INT128 BY VALUE PREC
               BY REFERENCE X-VALUE RMD-DETAIL RETURNING RC
           MOVE 3 TO RMI-LO
           CALL "rm_padic_from_integer" USING BY VALUE PRIME
               BY REFERENCE RMI-INT128 BY VALUE PREC
               BY REFERENCE Y-VALUE RMD-DETAIL RETURNING RC
           CALL "rm_padic_div" USING BY REFERENCE X-VALUE Y-VALUE
               Z-VALUE RMD-DETAIL RETURNING RC
           DISPLAY "status " RC
           MOVE Z-VAL TO SHOW-VAL
           MOVE Z-UNIT TO SHOW-UNIT
           MOVE Z-PREC TO SHOW-PREC
           DISPLAY "7/3 in the 5-adic numbers: valuation " SHOW-VAL
               " unit " SHOW-UNIT " precision " SHOW-PREC
           MOVE 0 TO Y-UNIT
           MOVE 0 TO Y-PREC
           CALL "rm_padic_div" USING BY REFERENCE X-VALUE Y-VALUE
               Z-VALUE RMD-DETAIL RETURNING RC
           DISPLAY "dividing by zero: status " RC
           INSPECT RMD-REASON REPLACING ALL X"00" BY SPACE
           DISPLAY "reason: " FUNCTION TRIM(RMD-REASON TRAILING)
           STOP RUN.
