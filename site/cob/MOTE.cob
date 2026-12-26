       IDENTIFICATION DIVISION.
       PROGRAM-ID. MOTE.
      * One grain of pollen: a soft gold dot.
       DATA DIVISION.
       LOCAL-STORAGE SECTION.
       01 R                    COMP-1.
       LINKAGE SECTION.
       01 GLOW.
          05 GLOW-A            COMP-1.
       01 POINT-AT.
          05 POINT-X           COMP-1.
          05 POINT-Y           COMP-1.
       01 COLOR-OUT.
          05 OUT-R             COMP-1.
          05 OUT-G             COMP-1.
          05 OUT-B             COMP-1.
          05 OUT-A             COMP-1.
       PROCEDURE DIVISION USING GLOW POINT-AT COLOR-OUT.
       SHINE.
           COMPUTE R = FUNCTION SQRT((POINT-X - 0.5) ** 2
                                   + (POINT-Y - 0.5) ** 2) * 2
           MOVE 1 TO OUT-R
           MOVE 0.88 TO OUT-G
           MOVE 0.45 TO OUT-B
           COMPUTE OUT-A = GLOW-A * FUNCTION MAX(0, 1 - R) ** 1.5
           GOBACK.
