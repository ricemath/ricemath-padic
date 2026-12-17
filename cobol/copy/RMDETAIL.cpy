      * rm_padic_error_detail (208 bytes).
       01 RMD-DETAIL.
          05 RMD-CODE            USAGE BINARY-LONG SIGNED.
          05 RMD-SET             USAGE BINARY-LONG UNSIGNED.
          05 RMD-EXPECTED        USAGE UNSIGNED-LONG.
          05 RMD-FOUND           USAGE UNSIGNED-LONG.
          05 RMD-INDEX           USAGE UNSIGNED-LONG.
          05 RMD-EXPECTED-VALUE  COMP-2.
          05 RMD-FOUND-VALUE     COMP-2.
          05 RMD-FIELD           PIC X(32).
          05 RMD-REASON          PIC X(128).
