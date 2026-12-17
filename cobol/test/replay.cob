      * Replays the fixtures of the repository through the C library,
      * called with CALL from COBOL. Run from the repository root.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIXT ASSIGN TO "tests/fixtures/exact.tsv"
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD FIXT.
       01 REC                      PIC X(4096).
       WORKING-STORAGE SECTION.
       COPY RMCODES.
       COPY RMVALUE REPLACING LEADING ==RMV-== BY ==A-==.
       COPY RMVALUE REPLACING LEADING ==RMV-== BY ==B-==.
       COPY RMVALUE REPLACING LEADING ==RMV-== BY ==O-==.
       COPY RMVALUE REPLACING LEADING ==RMV-== BY ==E-==.
       COPY RMINT128.
       COPY RMDETAIL.
       01 RC                       USAGE BINARY-LONG SIGNED.
       01 KIND                     USAGE BINARY-LONG SIGNED.
       01 OUT-INT                  USAGE BINARY-LONG SIGNED.
       01 OUT-UINT                 USAGE BINARY-LONG UNSIGNED.
       01 K-P                      USAGE UNSIGNED-LONG.
       01 K-VAL                    USAGE BINARY-LONG SIGNED.
       01 K-UNIT                   USAGE UNSIGNED-LONG.
       01 K-PREC                   USAGE BINARY-LONG UNSIGNED.
       01 K-N                      USAGE UNSIGNED-LONG.
       01 WIDE                     PIC S9(21).
       01 NULL-PTR                 USAGE POINTER.
       01 EXP-N                    USAGE BINARY-DOUBLE SIGNED.
       01 PRIME                    USAGE UNSIGNED-LONG.
       01 PREC32                   USAGE BINARY-LONG UNSIGNED.
       01 F-FN                     PIC X(40).
       01 F-CASE                   PIC X(40).
       01 F-P                      PIC X(40).
       01 F-ARGS                   PIC X(2000).
       01 F-ERR                    PIC X(60).
       01 F-O                      PIC X(400).
       01 ARG1                     PIC X(400).
       01 ARG2                     PIC X(400).
       01 PV-TEXT                  PIC X(400).
       01 PV-T1                    PIC X(60).
       01 PV-T2                    PIC X(60).
       01 PV-T3                    PIC X(60).
       01 PV-V                     PIC S9(12).
       01 PV-U                     PIC 9(20).
       01 PV-R                     PIC 9(12).
       01 WS-LEN                   PIC 9(6).
       01 WS-AT                    PIC 9(6).
       01 CHECKED                  PIC 9(8) VALUE 0.
       01 SKIPPED                  PIC 9(8) VALUE 0.
       01 FAILED                   PIC 9(8) VALUE 0.
       01 LINE-NO                  PIC 9(8) VALUE 0.
       01 EOF-FLAG                 PIC X VALUE "N".
       01 DO-SKIP                  PIC X VALUE "N".
       01 WS-GOOD                  PIC X VALUE "Y".
       01 WS-NAME                  PIC X(40).
       LINKAGE SECTION.
       01 TEXT-VIEW                PIC X(80).
       PROCEDURE DIVISION.
       MAIN-PARA.
           PERFORM DIRECT-TESTS
           OPEN INPUT FIXT
           PERFORM UNTIL EOF-FLAG = "Y"
               READ FIXT
                   AT END MOVE "Y" TO EOF-FLAG
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE FIXT
           DISPLAY "replay: checked " CHECKED " skipped " SKIPPED
               " failed " FAILED
           IF CHECKED < 1000 OR FAILED > 0
               DISPLAY "replay: FAILED"
               STOP RUN RETURNING 1
           END-IF
           DISPLAY "replay: all rows agree"
           STOP RUN RETURNING 0.

      * Given input the C library rejects, when a function is called,
      * then the caller gets a status and the process does not stop.
       DIRECT-TESTS.
           CALL "rm_padic_neg" USING BY VALUE NULL-PTR NULL-PTR
               NULL-PTR RETURNING RC
           CALL "rm_padic_error_kind" USING BY VALUE RC RETURNING KIND
           IF KIND NOT = RM-PADIC-NULL-POINTER
               DISPLAY "FAIL: null pointer kind " KIND
               ADD 1 TO FAILED
           END-IF
           MOVE 4 TO K-P
           MOVE 0 TO K-VAL
           MOVE 1 TO K-UNIT
           MOVE 3 TO K-PREC
           CALL "rm_padic_new" USING BY VALUE K-P K-VAL K-UNIT K-PREC
               BY REFERENCE O-VALUE RMD-DETAIL RETURNING RC
           CALL "rm_padic_error_kind" USING BY VALUE RC RETURNING KIND
           IF KIND NOT = RM-PADIC-INVALID-INPUT
               DISPLAY "FAIL: composite prime kind " KIND
               ADD 1 TO FAILED
           END-IF
           IF RMD-REASON = SPACES
               DISPLAY "FAIL: no reason text"
               ADD 1 TO FAILED
           END-IF
           MOVE 5 TO K-P
           MOVE 3 TO K-UNIT
           MOVE 4 TO K-PREC
           CALL "rm_padic_new" USING BY VALUE K-P K-VAL K-UNIT K-PREC
               BY REFERENCE O-VALUE BY VALUE NULL-PTR RETURNING RC
           IF RC NOT = 0 OR O-P NOT = 5 OR O-UNIT NOT = 3
               DISPLAY "FAIL: rm_padic_new " RC
               ADD 1 TO FAILED
           END-IF
           CALL "rm_padic_version" RETURNING NULL-PTR
           IF NULL-PTR = NULL
               DISPLAY "FAIL: version is null"
               ADD 1 TO FAILED
           ELSE
               SET ADDRESS OF TEXT-VIEW TO NULL-PTR
               DISPLAY "library version " TEXT-VIEW(1:12)
           END-IF
           SET NULL-PTR TO NULL
           MOVE 100 TO K-N
           CALL "rm_padic_factorial_valuation" USING BY VALUE K-P K-N
               BY REFERENCE EXP-N RMD-DETAIL RETURNING RC
           IF RC NOT = 0 OR EXP-N NOT = 24
               DISPLAY "FAIL: factorial_valuation " RC " " EXP-N
                   " " RMD-REASON(1:60)
               ADD 1 TO FAILED
           END-IF.

       ONE-ROW.
           ADD 1 TO LINE-NO
           IF REC(1:1) = "#" OR REC(1:8) = "function"
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F-FN F-CASE F-P F-ARGS F-ERR F-O
           UNSTRING REC DELIMITED BY X"09" INTO
               F-FN F-CASE F-P F-ARGS F-ERR F-O
           MOVE SPACES TO ARG1 ARG2
           UNSTRING F-ARGS DELIMITED BY ";" INTO ARG1 ARG2
           MOVE "N" TO DO-SKIP
           MOVE "Y" TO WS-GOOD
           IF F-P = SPACES
               MOVE "Y" TO DO-SKIP
           END-IF
           MOVE ZERO TO WS-AT
           INSPECT F-ARGS TALLYING WS-AT FOR ALL "@"
           IF WS-AT > 0
               MOVE "Y" TO DO-SKIP
           END-IF
           IF DO-SKIP = "N"
               COMPUTE PRIME = FUNCTION NUMVAL(F-P)
               MOVE PRIME TO A-P B-P O-P E-P
               PERFORM DISPATCH
           END-IF
           IF DO-SKIP = "Y"
               ADD 1 TO SKIPPED
           END-IF.

       DISPATCH.
           MOVE F-FN TO WS-NAME
           EVALUATE WS-NAME
               WHEN "add" PERFORM DO-BINARY
               WHEN "sub" PERFORM DO-BINARY
               WHEN "mul" PERFORM DO-BINARY
               WHEN "div" PERFORM DO-BINARY
               WHEN "neg" PERFORM DO-UNARY
               WHEN "inverse" PERFORM DO-UNARY
               WHEN "log" PERFORM DO-UNARY
               WHEN "exp" PERFORM DO-UNARY
               WHEN "morita_gamma" PERFORM DO-UNARY
               WHEN "sqrt" PERFORM DO-UNARY
               WHEN "is_square" PERFORM DO-IS-SQUARE
               WHEN "pow" PERFORM DO-POW
               WHEN "teichmuller" PERFORM DO-TEICH
               WHEN "from_integer" PERFORM DO-FROM-INT
               WHEN "valuation" PERFORM DO-VALUATION
               WHEN OTHER MOVE "Y" TO DO-SKIP
           END-EVALUATE.

      * Read "v:u:r" of PV-TEXT into PV-V, PV-U, PV-R.
       PARSE-VALUE.
           MOVE SPACES TO PV-T1 PV-T2 PV-T3
           UNSTRING PV-TEXT DELIMITED BY ":" INTO PV-T1 PV-T2 PV-T3
           COMPUTE PV-V = FUNCTION NUMVAL(PV-T1)
           COMPUTE PV-U = FUNCTION NUMVAL(PV-T2)
           COMPUTE PV-R = FUNCTION NUMVAL(PV-T3).

       LOAD-A.
           MOVE ARG1 TO PV-TEXT
           PERFORM PARSE-VALUE
           MOVE PV-V TO A-VAL
           MOVE PV-U TO A-UNIT
           MOVE PV-R TO A-PREC.

       LOAD-B.
           MOVE ARG2 TO PV-TEXT
           PERFORM PARSE-VALUE
           MOVE PV-V TO B-VAL
           MOVE PV-U TO B-UNIT
           MOVE PV-R TO B-PREC.

       LOAD-EXPECTED.
           MOVE F-O TO PV-TEXT
           PERFORM PARSE-VALUE
           MOVE PV-V TO E-VAL
           MOVE PV-U TO E-UNIT
           MOVE PV-R TO E-PREC.

       DO-UNARY.
           PERFORM LOAD-A
           MOVE ZERO TO O-UNIT O-VAL O-PREC
           EVALUATE WS-NAME
               WHEN "neg"
                   CALL "rm_padic_neg" USING BY REFERENCE A-VALUE
                       O-VALUE RMD-DETAIL RETURNING RC
               WHEN "inverse"
                   CALL "rm_padic_inverse" USING BY REFERENCE A-VALUE
                       O-VALUE RMD-DETAIL RETURNING RC
               WHEN "log"
                   CALL "rm_padic_log" USING BY REFERENCE A-VALUE
                       O-VALUE RMD-DETAIL RETURNING RC
               WHEN "exp"
                   CALL "rm_padic_exp" USING BY REFERENCE A-VALUE
                       O-VALUE RMD-DETAIL RETURNING RC
               WHEN "morita_gamma"
                   CALL "rm_padic_morita_gamma" USING BY REFERENCE
                       A-VALUE O-VALUE RMD-DETAIL RETURNING RC
               WHEN "sqrt"
                   CALL "rm_padic_sqrt" USING BY REFERENCE A-VALUE
                       O-VALUE RMD-DETAIL RETURNING RC
           END-EVALUATE
           PERFORM CHECK-VALUE.

       DO-BINARY.
           PERFORM LOAD-A
           PERFORM LOAD-B
           MOVE ZERO TO O-UNIT O-VAL O-PREC
           EVALUATE WS-NAME
               WHEN "add"
                   CALL "rm_padic_add" USING BY REFERENCE A-VALUE
                       B-VALUE O-VALUE RMD-DETAIL RETURNING RC
               WHEN "sub"
                   CALL "rm_padic_sub" USING BY REFERENCE A-VALUE
                       B-VALUE O-VALUE RMD-DETAIL RETURNING RC
               WHEN "mul"
                   CALL "rm_padic_mul" USING BY REFERENCE A-VALUE
                       B-VALUE O-VALUE RMD-DETAIL RETURNING RC
               WHEN "div"
                   CALL "rm_padic_div" USING BY REFERENCE A-VALUE
                       B-VALUE O-VALUE RMD-DETAIL RETURNING RC
           END-EVALUATE
           PERFORM CHECK-VALUE.

       DO-POW.
           PERFORM LOAD-A
           COMPUTE EXP-N = FUNCTION NUMVAL(ARG2)
           MOVE ZERO TO O-UNIT O-VAL O-PREC
           CALL "rm_padic_pow" USING BY REFERENCE A-VALUE
               BY VALUE EXP-N
               BY REFERENCE O-VALUE RMD-DETAIL RETURNING RC
           PERFORM CHECK-VALUE.

       DO-TEICH.
           COMPUTE EXP-N = FUNCTION NUMVAL(ARG1)
           COMPUTE PREC32 = FUNCTION NUMVAL(ARG2)
           MOVE EXP-N TO A-UNIT
           MOVE ZERO TO O-UNIT O-VAL O-PREC
           CALL "rm_padic_teichmuller" USING BY VALUE PRIME A-UNIT
               PREC32 BY REFERENCE O-VALUE RMD-DETAIL RETURNING RC
           PERFORM CHECK-VALUE.

       DO-FROM-INT.
           MOVE ZERO TO WS-LEN
           INSPECT ARG1 TALLYING WS-LEN FOR CHARACTERS BEFORE INITIAL
               SPACE
           IF WS-LEN > 17
               MOVE "Y" TO DO-SKIP
               EXIT PARAGRAPH
           END-IF
           COMPUTE EXP-N = FUNCTION NUMVAL(ARG1)
           COMPUTE PREC32 = FUNCTION NUMVAL(ARG2)
      *    Sign-extend a 64-bit integer to two 64-bit halves.
           PERFORM SPLIT-N
           MOVE ZERO TO O-UNIT O-VAL O-PREC
           CALL "rm_padic_from_integer" USING BY VALUE PRIME
               BY REFERENCE RMI-INT128 BY VALUE PREC32
               BY REFERENCE O-VALUE RMD-DETAIL RETURNING RC
           PERFORM CHECK-VALUE.

       DO-IS-SQUARE.
           PERFORM LOAD-A
           MOVE -1 TO OUT-INT
           CALL "rm_padic_is_square" USING BY REFERENCE A-VALUE
               OUT-INT RMD-DETAIL RETURNING RC
           MOVE "Y" TO WS-GOOD
           IF F-ERR = "-"
               IF RC NOT = 0
                   MOVE "N" TO WS-GOOD
               ELSE
                   COMPUTE EXP-N = FUNCTION NUMVAL(F-O)
                   IF EXP-N NOT = OUT-INT
                       MOVE "N" TO WS-GOOD
                   END-IF
               END-IF
           ELSE
               PERFORM CHECK-ERROR-KIND
           END-IF
           PERFORM REPORT-RESULT.

       DO-VALUATION.
           MOVE ZERO TO WS-LEN
           INSPECT ARG1 TALLYING WS-LEN FOR CHARACTERS BEFORE INITIAL
               SPACE
           IF WS-LEN > 17
               MOVE "Y" TO DO-SKIP
               EXIT PARAGRAPH
           END-IF
           COMPUTE EXP-N = FUNCTION NUMVAL(ARG1)
           PERFORM SPLIT-N
           MOVE 0 TO OUT-UINT
           CALL "rm_padic_valuation" USING BY VALUE PRIME
               BY REFERENCE RMI-INT128 OUT-UINT RMD-DETAIL
               RETURNING RC
           MOVE "Y" TO WS-GOOD
           IF F-ERR = "-"
               COMPUTE EXP-N = FUNCTION NUMVAL(F-O)
               IF RC NOT = 0 OR EXP-N NOT = OUT-UINT
                   MOVE "N" TO WS-GOOD
               END-IF
           ELSE
               PERFORM CHECK-ERROR-KIND
           END-IF
           PERFORM REPORT-RESULT.

      * Sign-extend the 64-bit integer EXP-N to two 64-bit halves.
       SPLIT-N.
           IF EXP-N < 0
               COMPUTE WIDE = 18446744073709551616 + EXP-N
               MOVE WIDE TO RMI-LO
               MOVE 18446744073709551615 TO RMI-HI
           ELSE
               MOVE EXP-N TO RMI-LO
               MOVE 0 TO RMI-HI
           END-IF.

       CHECK-ERROR-KIND.
           IF RC = 0
               MOVE "N" TO WS-GOOD
           ELSE
               CALL "rm_padic_error_kind" USING BY VALUE RC
                   RETURNING KIND
               IF F-ERR(1:7) = "NoValue" AND KIND NOT = 2
                   MOVE "N" TO WS-GOOD
               END-IF
               IF F-ERR(1:12) = "InvalidInput" AND KIND NOT = 1
                   MOVE "N" TO WS-GOOD
               END-IF
           END-IF.

       CHECK-VALUE.
           MOVE "Y" TO WS-GOOD
           IF F-ERR = "-"
               PERFORM LOAD-EXPECTED
               IF RC NOT = 0 OR O-P NOT = E-P OR O-UNIT NOT = E-UNIT
                   OR O-VAL NOT = E-VAL OR O-PREC NOT = E-PREC
                   MOVE "N" TO WS-GOOD
               END-IF
           ELSE
               PERFORM CHECK-ERROR-KIND
           END-IF
           PERFORM REPORT-RESULT.

       REPORT-RESULT.
           ADD 1 TO CHECKED
           IF WS-GOOD = "N"
               ADD 1 TO FAILED
               IF FAILED < 21
                   DISPLAY "FAIL: line " LINE-NO " " F-FN " " F-CASE
                       " code " RC
               END-IF
           END-IF.
