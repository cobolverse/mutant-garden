       IDENTIFICATION DIVISION.
       PROGRAM-ID. SOIL.
      * The ground the garden grows in, CALLed once for every pixel:
      * the sky, the hills, the grass, and a tilled bed for each
      * program that cobmut tried. BEDS gives each bed's corners on
      * the ground, as depth (0 near, 1 far) and across (-1 to 1).
       DATA DIVISION.
       LOCAL-STORAGE SECTION.
       01 X                    COMP-1.
       01 Y                    COMP-1.
       01 Z                    COMP-1.
       01 ACROSS               COMP-1.
       01 HILL                 COMP-1.
       01 SHADE                COMP-1.
       01 FURROW               COMP-1.
       01 RIM                  COMP-1.
       01 SUN                  COMP-1.
       01 HAZE                 COMP-1.
       01 BED-NO               PIC S9(4) COMP-5.
       01 IN-BED               PIC S9(4) COMP-5.
       LINKAGE SECTION.
       01 FRAME.
          05 SCREEN-W          COMP-1.
          05 SCREEN-H          COMP-1.
          05 CLOCK             COMP-1.
          05 ROW-DZ            COMP-1.
          05 BED-COUNT         COMP-1.
          05 CHOSEN-BED        COMP-1.
       01 PIXEL.
          05 PIXEL-X           COMP-1.
          05 PIXEL-Y           COMP-1.
       01 BEDS.
          05 BED OCCURS 16 TIMES.
             10 BED-NEAR       COMP-1.
             10 BED-FAR        COMP-1.
             10 BED-LEFT       COMP-1.
             10 BED-RIGHT      COMP-1.
       01 COLOR-OUT.
          05 OUT-R             COMP-1.
          05 OUT-G             COMP-1.
          05 OUT-B             COMP-1.
       PROCEDURE DIVISION USING FRAME PIXEL BEDS COLOR-OUT.
       LOOK-AT-THE-GROUND.
           COMPUTE X = PIXEL-X / SCREEN-W * 2 - 1
           COMPUTE Y = PIXEL-Y / SCREEN-H * 2 - 1
      *    The ground runs from Y -0.96 (near) to 0.30 (far), and gets
      *    narrower as it goes. app.js places the plants the same way.
           COMPUTE Z = (Y + 0.96) / 1.26
           COMPUTE HILL = 0.36 + 0.045 * FUNCTION SIN(X * 2.9 + 1.2)
                  + 0.025 * FUNCTION SIN(X * 7.3 + 0.4)
           EVALUATE TRUE
               WHEN Y > HILL
                   PERFORM PAINT-THE-SKY
               WHEN Z > 1
                   PERFORM PAINT-THE-HILLS
               WHEN OTHER
                   COMPUTE ACROSS = X / (1 - 0.42 * Z)
                   PERFORM PAINT-THE-GRASS
                   PERFORM FIND-THE-BED
                   IF IN-BED > 0
                       PERFORM PAINT-THE-BED
                   END-IF
                   PERFORM ADD-THE-HAZE
           END-EVALUATE
           GOBACK.
       PAINT-THE-SKY.
           COMPUTE SHADE = (Y - HILL) / (1 - HILL)
           COMPUTE OUT-R = 0.98 - 0.58 * SHADE
           COMPUTE OUT-G = 0.86 - 0.30 * SHADE
           COMPUTE OUT-B = 0.72 + 0.12 * SHADE
      *    A low sun, and a glow around it.
           COMPUTE SUN = FUNCTION SQRT(((X - 0.12) * SCREEN-W
                  / SCREEN-H) ** 2 + (Y - 0.62) ** 2)
           IF SUN < 0.07
               MOVE 1 TO OUT-R
               MOVE 0.96 TO OUT-G
               MOVE 0.82 TO OUT-B
           ELSE
               COMPUTE SHADE = 0.35 * FUNCTION EXP(-SUN * 5)
               COMPUTE OUT-R = FUNCTION MIN(1, OUT-R + SHADE)
               COMPUTE OUT-G = FUNCTION MIN(1, OUT-G + SHADE * 0.8)
               COMPUTE OUT-B = FUNCTION MIN(1, OUT-B + SHADE * 0.4)
           END-IF.
       PAINT-THE-HILLS.
           COMPUTE SHADE = (Y - 0.30) / (HILL - 0.30 + 0.001)
           COMPUTE OUT-R = 0.42 + 0.20 * SHADE
           COMPUTE OUT-G = 0.56 + 0.14 * SHADE
           COMPUTE OUT-B = 0.50 + 0.18 * SHADE.
       PAINT-THE-GRASS.
           COMPUTE SHADE = 0.025 * FUNCTION SIN(ACROSS * 37
                  + 5 * FUNCTION SIN(Z * 17))
                  + 0.02 * FUNCTION SIN(Z * 90 + ACROSS * 11)
                  + 0.015 * FUNCTION SIN(ACROSS * 300 + Z * 410)
           COMPUTE OUT-R = 0.30 + SHADE + 0.08 * Z
           COMPUTE OUT-G = 0.50 + SHADE + 0.06 * Z
           COMPUTE OUT-B = 0.22 + SHADE * 0.5 + 0.06 * Z.
       FIND-THE-BED.
           MOVE 0 TO IN-BED
           PERFORM VARYING BED-NO FROM 1 BY 1 UNTIL BED-NO > 16
               IF BED-NO <= BED-COUNT
                  AND Z >= BED-NEAR(BED-NO) AND Z <= BED-FAR(BED-NO)
                  AND ACROSS >= BED-LEFT(BED-NO)
                  AND ACROSS <= BED-RIGHT(BED-NO)
                   MOVE BED-NO TO IN-BED
               END-IF
           END-PERFORM.
       PAINT-THE-BED.
      *    Tilled soil: a furrow between every row of plants, and a
      *    timber edge all round.
           COMPUTE FURROW = FUNCTION COS((Z - BED-NEAR(IN-BED))
                  / ROW-DZ * 6.2832)
           COMPUTE SHADE = 0.86 + 0.14 * FURROW
                  + 0.03 * FUNCTION SIN(ACROSS * 230 + Z * 57)
           IF IN-BED - 1 = CHOSEN-BED
               COMPUTE SHADE = SHADE * 1.18
           END-IF
           COMPUTE OUT-R = 0.40 * SHADE
           COMPUTE OUT-G = 0.27 * SHADE
           COMPUTE OUT-B = 0.17 * SHADE
           COMPUTE RIM = FUNCTION MIN(
                  FUNCTION MIN(Z - BED-NEAR(IN-BED),
                               BED-FAR(IN-BED) - Z) * 2.2,
                  FUNCTION MIN(ACROSS - BED-LEFT(IN-BED),
                               BED-RIGHT(IN-BED) - ACROSS))
           IF RIM < 0.009
               COMPUTE SHADE = 0.9 + 0.1 * FUNCTION SIN(ACROSS * 40
                      + Z * 90)
               COMPUTE OUT-R = 0.62 * SHADE
               COMPUTE OUT-G = 0.45 * SHADE
               COMPUTE OUT-B = 0.27 * SHADE
           END-IF.
       ADD-THE-HAZE.
           COMPUTE HAZE = 0.45 * Z * Z
           COMPUTE OUT-R = OUT-R + (0.80 - OUT-R) * HAZE
           COMPUTE OUT-G = OUT-G + (0.82 - OUT-G) * HAZE
           COMPUTE OUT-B = OUT-B + (0.74 - OUT-B) * HAZE.
