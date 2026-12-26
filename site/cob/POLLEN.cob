       IDENTIFICATION DIVISION.
       PROGRAM-ID. POLLEN.
      * Pollen, a vertex program drawn as points: each grain belongs
      * to one plant and drifts up from its flower. Only survivors
      * have flowers, so a garden with good tests is a still one.
       DATA DIVISION.
       LOCAL-STORAGE SECTION.
       01 PLANT-NO             PIC S9(9) COMP-5.
       01 HASH-A               COMP-1.
       01 HASH-B               COMP-1.
       01 LIFE                 COMP-1.
       LINKAGE SECTION.
       01 FRAME.
          05 SCREEN-W          COMP-1.
          05 SCREEN-H          COMP-1.
          05 CLOCK             COMP-1.
          05 PLANTS            COMP-1.
       01 VERTEX.
          05 VERTEX-NO         PIC S9(9) COMP-5.
       01 PLOTS.
          05 PLOT OCCURS 2048 TIMES.
             10 PLOT-X         COMP-1.
             10 PLOT-Y         COMP-1.
             10 PLOT-SIZE      COMP-1.
             10 PLOT-PHASE     COMP-1.
       01 LOOKS.
          05 LOOK OCCURS 2048 TIMES.
             10 LOOK-STATUS    COMP-1.
             10 LOOK-OP        COMP-1.
             10 LOOK-DIM       COMP-1.
             10 LOOK-HOW       COMP-1.
       01 PLACE.
          05 PLACE-X           COMP-1.
          05 PLACE-Y           COMP-1.
       01 POINT-SIZE           COMP-1.
       01 GLOW.
          05 GLOW-A            COMP-1.
       PROCEDURE DIVISION USING FRAME VERTEX PLOTS LOOKS PLACE
                                POINT-SIZE GLOW.
       LET-ONE-FLY.
           COMPUTE PLANT-NO = FUNCTION MOD(VERTEX-NO * 7919,
                  FUNCTION MAX(1, PLANTS)) + 1
           COMPUTE HASH-A = FUNCTION FRACTION-PART(FUNCTION ABS(
                  FUNCTION SIN(VERTEX-NO * 12.9898) * 43758.547))
           COMPUTE HASH-B = FUNCTION FRACTION-PART(FUNCTION ABS(
                  FUNCTION SIN(VERTEX-NO * 78.233) * 12543.913))
           MOVE 0 TO POINT-SIZE GLOW-A
           MOVE 9 TO PLACE-X PLACE-Y
           IF LOOK-STATUS(PLANT-NO) = 1 AND LOOK-DIM(PLANT-NO) = 0
               COMPUTE LIFE = FUNCTION FRACTION-PART(CLOCK
                      * (0.07 + 0.06 * HASH-B) + HASH-A)
               COMPUTE PLACE-X = PLOT-X(PLANT-NO)
                      + (0.05 * FUNCTION SIN(LIFE * 6 + HASH-B * 9)
                      + 0.6 * LIFE * (HASH-A - 0.5))
                      * PLOT-SIZE(PLANT-NO) * SCREEN-H / SCREEN-W
               COMPUTE PLACE-Y = PLOT-Y(PLANT-NO)
                      + PLOT-SIZE(PLANT-NO) * (0.74 + 2.2 * LIFE)
               COMPUTE POINT-SIZE = (2 + 3 * HASH-B)
                      * SCREEN-H / 900 * (1 - LIFE * 0.6)
               COMPUTE GLOW-A = 0.85 * (1 - LIFE)
                      * FUNCTION MIN(1, LIFE * 8)
           END-IF
           GOBACK.
