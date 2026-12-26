      * bank.cbl -- a small account program for cobmut's examples.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY ACCOUNT.
       01 WS-AMOUNT          PIC 9(7)V99  VALUE 0.
       01 WS-FEE             PIC 9(3)V99  VALUE 0.
       01 WS-RESULT          PIC X(8)     VALUE SPACES.
       01 WS-DAYS            PIC 9(3)     VALUE 0.
       01 WS-RATE            PIC 9V9(4)   VALUE 0.
       01 WS-INTEREST        PIC 9(7)V99  VALUE 0.
       01 WS-I               PIC 9(3)     VALUE 0.
       PROCEDURE DIVISION.
       MAIN-LOGIC.
           STOP RUN.

       DEPOSIT.
           IF ACCT-FROZEN
               MOVE "FROZEN" TO WS-RESULT
           ELSE
               ADD WS-AMOUNT TO ACCT-BALANCE
                   ON SIZE ERROR MOVE "OVERFLOW" TO WS-RESULT
                   NOT ON SIZE ERROR MOVE "OK" TO WS-RESULT
               END-ADD
           END-IF.

       WITHDRAW.
           MOVE 0 TO WS-FEE
           IF WS-AMOUNT IS GREATER THAN OR EQUAL TO 500
               MOVE 2.50 TO WS-FEE
           END-IF
           IF ACCT-BALANCE - WS-AMOUNT - WS-FEE < 0 - ACCT-LIMIT
              OR ACCT-FROZEN
               MOVE "DECLINED" TO WS-RESULT
           ELSE
               SUBTRACT WS-AMOUNT FROM ACCT-BALANCE
               SUBTRACT WS-FEE FROM ACCT-BALANCE
               MOVE "OK" TO WS-RESULT
           END-IF.

       ACCRUE.
           MOVE ZERO TO WS-INTEREST
           EVALUATE TRUE
               WHEN ACCT-BALANCE NOT > 0
                   MOVE 0 TO WS-RATE
               WHEN ACCT-BALANCE < 10000
                   MOVE 0.0100 TO WS-RATE
               WHEN OTHER
                   MOVE 0.0200 TO WS-RATE
           END-EVALUATE
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > WS-DAYS
               COMPUTE WS-INTEREST ROUNDED =
                   WS-INTEREST + ACCT-BALANCE * WS-RATE / 365
           END-PERFORM
           MULTIPLY 1 BY WS-INTEREST.
