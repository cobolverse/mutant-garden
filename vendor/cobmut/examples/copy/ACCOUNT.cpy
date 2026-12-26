       01 ACCT.
          05 ACCT-BALANCE     PIC S9(7)V99 VALUE 0.
          05 ACCT-LIMIT       PIC 9(7)V99  VALUE 0.
          05 ACCT-STATUS      PIC X        VALUE "O".
             88 ACCT-OPEN     VALUE "O".
             88 ACCT-FROZEN   VALUE "F".
