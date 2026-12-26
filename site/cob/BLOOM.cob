       IDENTIFICATION DIVISION.
       PROGRAM-ID. BLOOM.
      * One plant, painted on the card STEM puts up. The card is in
      * plant units: across -0.62 to 0.62, up from the soil, 0, to
      * 1. A survivor stands and flowers, its petals the colour of
      * the operator that made it. A killed mutant wilts: a test
      * that failed leaves it brown with its petals on the ground,
      * one that hung leaves it frosted, and one that crashed leaves
      * it scorched. An invalid mutant is a stone.
       DATA DIVISION.
       LOCAL-STORAGE SECTION.
       01 PX                   COMP-1.
       01 PY                   COMP-1.
       01 AA                   COMP-1.
       01 SIDE                 COMP-1.
       01 STEP-NO              PIC S9(4) COMP-5.
       01 PETAL-NO             PIC S9(4) COMP-5.
       01 PETALS               PIC S9(4) COMP-5.
       01 T                    COMP-1.
       01 TH                   COMP-1.
       01 LEAN                 COMP-1.
       01 CURL                 COMP-1.
       01 LEN                  COMP-1.
       01 SX                   COMP-1.
       01 SY                   COMP-1.
       01 OX                   COMP-1.
       01 OY                   COMP-1.
       01 LX                   COMP-1.
       01 LY                   COMP-1.
       01 LTH                  COMP-1.
       01 BAX                  COMP-1.
       01 BAY                  COMP-1.
       01 PAX                  COMP-1.
       01 PAY                  COMP-1.
       01 H                    COMP-1.
       01 D                    COMP-1.
       01 DMIN                 COMP-1.
       01 TMIN                 COMP-1.
       01 EDGE                 COMP-1.
       01 ANG                  COMP-1.
       01 CX                   COMP-1.
       01 CY                   COMP-1.
       01 ALONG                COMP-1.
       01 ACROSS               COMP-1.
       01 LONG-AXIS            COMP-1.
       01 SHORT-AXIS           COMP-1.
       01 R                    COMP-1.
       01 RADIUS               COMP-1.
       01 CU                   COMP-1.
       01 SU                   COMP-1.
       01 CN                   COMP-1.
       01 SN                   COMP-1.
       01 SPARE                COMP-1.
       01 SHADE                COMP-1.
       01 PAINT.
          05 PAINT-R           COMP-1.
          05 PAINT-G           COMP-1.
          05 PAINT-B           COMP-1.
          05 PAINT-A           COMP-1.
       01 LAYER.
          05 LAYER-R           COMP-1.
          05 LAYER-G           COMP-1.
          05 LAYER-B           COMP-1.
          05 LAYER-A           COMP-1.
       01 STALK.
          05 STALK-R           COMP-1.
          05 STALK-G           COMP-1.
          05 STALK-B           COMP-1.
       01 PETAL.
          05 PETAL-R           COMP-1.
          05 PETAL-G           COMP-1.
          05 PETAL-B           COMP-1.
       LINKAGE SECTION.
       01 SKIN.
          05 SKIN-U            COMP-1.
          05 SKIN-V            COMP-1.
       01 KIND.
          05 KIND-STATUS       COMP-1.
          05 KIND-OP           COMP-1.
          05 KIND-PICKED       COMP-1.
          05 KIND-DIM          COMP-1.
       01 FORM.
          05 FORM-BEND         COMP-1.
          05 FORM-AA           COMP-1.
          05 FORM-HOW          COMP-1.
          05 FORM-SEED         COMP-1.
       01 COLOR-OUT.
          05 OUT-R             COMP-1.
          05 OUT-G             COMP-1.
          05 OUT-B             COMP-1.
          05 OUT-A             COMP-1.
       PROCEDURE DIVISION USING SKIN KIND FORM COLOR-OUT.
       PAINT-THE-PLANT.
           MOVE SKIN-U TO PX
           MOVE SKIN-V TO PY
           MOVE FORM-AA TO AA
           MOVE 0 TO PAINT-R PAINT-G PAINT-B PAINT-A
           MOVE 1 TO SIDE
           IF FORM-SEED < 0.5
               MOVE -1 TO SIDE
           END-IF
           PERFORM PICK-THE-COLOURS
           PERFORM CAST-A-SHADOW
           IF KIND-PICKED > 0
               PERFORM DRAW-THE-RING
           END-IF
           IF KIND-STATUS = 2
               PERFORM LAY-A-STONE
           ELSE
               PERFORM GROW-THE-STEM
               PERFORM GROW-THE-LEAVES
               IF KIND-STATUS = 1
                   PERFORM OPEN-THE-FLOWER
               ELSE
                   PERFORM HANG-THE-BUD
                   IF FORM-HOW = 0
                       PERFORM DROP-THE-PETALS
                   END-IF
               END-IF
           END-IF
           MOVE PAINT-R TO OUT-R
           MOVE PAINT-G TO OUT-G
           MOVE PAINT-B TO OUT-B
           COMPUTE OUT-A = PAINT-A * (1 - 0.84 * KIND-DIM)
           GOBACK.

       PICK-THE-COLOURS.
      *    The operator gives the petals: ror rose, lcr orange, neg
      *    violet, aor blue, verb yellow, move pink, const white,
      *    del teal.
           EVALUATE KIND-OP
               WHEN 0
                   MOVE 0.93 TO PETAL-R
                   MOVE 0.27 TO PETAL-G
                   MOVE 0.36 TO PETAL-B
               WHEN 1
                   MOVE 0.99 TO PETAL-R
                   MOVE 0.58 TO PETAL-G
                   MOVE 0.16 TO PETAL-B
               WHEN 2
                   MOVE 0.64 TO PETAL-R
                   MOVE 0.40 TO PETAL-G
                   MOVE 0.95 TO PETAL-B
               WHEN 3
                   MOVE 0.27 TO PETAL-R
                   MOVE 0.60 TO PETAL-G
                   MOVE 0.99 TO PETAL-B
               WHEN 4
                   MOVE 0.99 TO PETAL-R
                   MOVE 0.86 TO PETAL-G
                   MOVE 0.22 TO PETAL-B
               WHEN 5
                   MOVE 0.99 TO PETAL-R
                   MOVE 0.55 TO PETAL-G
                   MOVE 0.78 TO PETAL-B
               WHEN 6
                   MOVE 0.97 TO PETAL-R
                   MOVE 0.97 TO PETAL-G
                   MOVE 0.93 TO PETAL-B
               WHEN OTHER
                   MOVE 0.30 TO PETAL-R
                   MOVE 0.86 TO PETAL-G
                   MOVE 0.78 TO PETAL-B
           END-EVALUATE
           COMPUTE PETALS = 5 + FUNCTION MOD(KIND-OP, 3)
           MOVE 0.25 TO STALK-R
           MOVE 0.56 TO STALK-G
           MOVE 0.20 TO STALK-B
           IF KIND-STATUS = 0
               EVALUATE FORM-HOW
      *            frost, for a mutant that hung until it timed out
                   WHEN 2
                       MOVE 0.70 TO STALK-R
                       MOVE 0.80 TO STALK-G
                       MOVE 0.88 TO STALK-B
                       COMPUTE PETAL-R = 0.80 + 0.12 * PETAL-R
                       COMPUTE PETAL-G = 0.88 + 0.08 * PETAL-G
                       MOVE 1 TO PETAL-B
      *            soot, for one that crashed the test
                   WHEN 1
                       MOVE 0.20 TO STALK-R
                       MOVE 0.16 TO STALK-G
                       MOVE 0.14 TO STALK-B
                       COMPUTE PETAL-R = 0.30 + 0.20 * PETAL-R
                       COMPUTE PETAL-G = 0.18 + 0.10 * PETAL-G
                       COMPUTE PETAL-B = 0.14 + 0.08 * PETAL-B
      *            a plain wilt, for one that a test failed
                   WHEN OTHER
                       MOVE 0.50 TO STALK-R
                       MOVE 0.42 TO STALK-G
                       MOVE 0.21 TO STALK-B
                       COMPUTE PETAL-R = 0.42 + 0.30 * PETAL-R
                       COMPUTE PETAL-G = 0.28 + 0.22 * PETAL-G
                       COMPUTE PETAL-B = 0.14 + 0.14 * PETAL-B
               END-EVALUATE
           END-IF.

       CAST-A-SHADOW.
           COMPUTE D = FUNCTION SQRT((PX / 0.30) ** 2
                  + ((PY - 0.005) / 0.045) ** 2)
           IF D < 1
               MOVE 0.05 TO LAYER-R
               MOVE 0.04 TO LAYER-G
               MOVE 0.02 TO LAYER-B
               COMPUTE LAYER-A = 0.30 * (1 - D)
               PERFORM ADD-THE-LAYER
           END-IF.

       DRAW-THE-RING.
           COMPUTE D = FUNCTION SQRT((PX / 0.46) ** 2
                  + ((PY - 0.01) / 0.075) ** 2)
           COMPUTE D = FUNCTION ABS(D - 1) * 0.075
           MOVE 0.014 TO EDGE
           PERFORM COVER
           MOVE 1 TO LAYER-R
           MOVE 0.93 TO LAYER-G
           MOVE 0.62 TO LAYER-B
           COMPUTE LAYER-A = LAYER-A * KIND-PICKED
           PERFORM ADD-THE-LAYER.

       GROW-THE-STEM.
      *    Ten short pieces, each turned a little more than the last:
      *    a survivor leans with the wind, a wilted stem curls over.
           EVALUATE TRUE
               WHEN KIND-STATUS = 1
                   MOVE 0.76 TO LEN
                   COMPUTE LEAN = FORM-BEND * 0.5
                   COMPUTE CURL = FORM-BEND
               WHEN FORM-HOW = 2
                   MOVE 0.64 TO LEN
                   COMPUTE LEAN = SIDE * 0.30 + FORM-BEND
                   COMPUTE CURL = SIDE * 0.9
               WHEN FORM-HOW = 1
                   MOVE 0.50 TO LEN
                   COMPUTE LEAN = SIDE * 0.20 + FORM-BEND
                   COMPUTE CURL = SIDE * 1.7
               WHEN OTHER
                   MOVE 0.66 TO LEN
                   COMPUTE LEAN = SIDE * 0.12 + FORM-BEND
                   COMPUTE CURL = SIDE * (2.5 + FORM-SEED * 0.6)
           END-EVALUATE
           MOVE 0 TO SX SY TMIN
           MOVE 9 TO DMIN
           MOVE LEAN TO TH
           PERFORM VARYING STEP-NO FROM 1 BY 1 UNTIL STEP-NO > 10
               MOVE SX TO OX
               MOVE SY TO OY
               COMPUTE T = STEP-NO / 10
               COMPUTE TH = LEAN + CURL * T * T
               COMPUTE SX = SX + FUNCTION SIN(TH) * LEN / 10
               COMPUTE SY = SY + FUNCTION COS(TH) * LEN / 10
               IF STEP-NO = 4
                   MOVE SX TO LX
                   MOVE SY TO LY
                   MOVE TH TO LTH
               END-IF
               COMPUTE BAX = SX - OX
               COMPUTE BAY = SY - OY
               COMPUTE PAX = PX - OX
               COMPUTE PAY = PY - OY
               COMPUTE H = (PAX * BAX + PAY * BAY)
                         / (BAX * BAX + BAY * BAY)
               COMPUTE H = FUNCTION MAX(0, FUNCTION MIN(1, H))
               COMPUTE D = FUNCTION SQRT((PAX - BAX * H) ** 2
                         + (PAY - BAY * H) ** 2)
               IF D < DMIN
                   MOVE D TO DMIN
                   COMPUTE TMIN = T - 0.1 + 0.1 * H
               END-IF
           END-PERFORM
           COMPUTE EDGE = 0.030 * (1 - 0.45 * TMIN)
           MOVE DMIN TO D
           PERFORM COVER
           COMPUTE SHADE = 0.72 + 0.28 * (1 - FUNCTION MIN(1,
                  DMIN / EDGE))
           COMPUTE LAYER-R = STALK-R * SHADE
           COMPUTE LAYER-G = STALK-G * SHADE
           COMPUTE LAYER-B = STALK-B * SHADE
           PERFORM ADD-THE-LAYER.

       GROW-THE-LEAVES.
           MOVE 0.085 TO LONG-AXIS
           MOVE 0.027 TO SHORT-AXIS
           PERFORM VARYING PETAL-NO FROM 1 BY 1 UNTIL PETAL-NO > 2
               IF KIND-STATUS = 1
                   COMPUTE ANG = LTH + (PETAL-NO * 2 - 3) * 0.95
               ELSE
                   COMPUTE ANG = LTH + (PETAL-NO * 2 - 3) * 2.15
               END-IF
               COMPUTE CX = LX + 0.078 * FUNCTION SIN(ANG)
               COMPUTE CY = LY + 0.078 * FUNCTION COS(ANG)
               PERFORM MEASURE-AN-ELLIPSE
               MOVE 0 TO EDGE
               PERFORM COVER
               COMPUTE SHADE = 1.12
               IF FUNCTION ABS(ACROSS) < 0.004
                   MOVE 0.8 TO SHADE
               END-IF
               COMPUTE LAYER-R = STALK-R * SHADE
               COMPUTE LAYER-G = STALK-G * SHADE
               COMPUTE LAYER-B = STALK-B * SHADE
               PERFORM ADD-THE-LAYER
           END-PERFORM.

       OPEN-THE-FLOWER.
      *    Petals round the end of the stem: the radius goes up and
      *    down PETALS times around, cos(PETALS * angle), worked out
      *    by turning a unit vector PETALS times.
           COMPUTE CU = PX - SX
           COMPUTE SU = PY - SY
           COMPUTE R = FUNCTION SQRT(CU * CU + SU * SU)
           IF R < 0.2
               IF R > 0.0001
                   COMPUTE CU = CU / R
                   COMPUTE SU = SU / R
               ELSE
                   MOVE 1 TO CU
                   MOVE 0 TO SU
               END-IF
               MOVE 1 TO CN
               MOVE 0 TO SN
               PERFORM VARYING PETAL-NO FROM 1 BY 1
                       UNTIL PETAL-NO > PETALS
                   COMPUTE SPARE = CN * CU - SN * SU
                   COMPUTE SN = CN * SU + SN * CU
                   MOVE SPARE TO CN
               END-PERFORM
               COMPUTE RADIUS = 0.140 * (0.60 + 0.40 * CN)
               COMPUTE D = R - RADIUS
               MOVE 0 TO EDGE
               PERFORM COVER
               COMPUTE SHADE = 0.70 + 0.38 * R / RADIUS
               IF CN < -0.80
                   COMPUTE SHADE = SHADE * 0.82
               END-IF
               COMPUTE LAYER-R = FUNCTION MIN(1, PETAL-R * SHADE)
               COMPUTE LAYER-G = FUNCTION MIN(1, PETAL-G * SHADE)
               COMPUTE LAYER-B = FUNCTION MIN(1, PETAL-B * SHADE)
               PERFORM ADD-THE-LAYER
      *        the eye of the flower
               COMPUTE D = R - 0.040
               PERFORM COVER
               MOVE 0.62 TO LAYER-R
               MOVE 0.36 TO LAYER-G
               MOVE 0.08 TO LAYER-B
               IF FUNCTION ABS(R - 0.026) < 0.006
                   MOVE 0.36 TO LAYER-R
                   MOVE 0.20 TO LAYER-G
                   MOVE 0.05 TO LAYER-B
               END-IF
               PERFORM ADD-THE-LAYER
           END-IF.

       HANG-THE-BUD.
      *    A closed head that hangs where the stem has curled to.
           MOVE 0.060 TO LONG-AXIS
           MOVE 0.034 TO SHORT-AXIS
           MOVE TH TO ANG
           COMPUTE CX = SX + 0.040 * FUNCTION SIN(ANG)
           COMPUTE CY = SY + 0.040 * FUNCTION COS(ANG)
           PERFORM MEASURE-AN-ELLIPSE
           MOVE 0 TO EDGE
           PERFORM COVER
           COMPUTE SHADE = 0.80 + 0.30 * FUNCTION MAX(0, 1 - D * 40)
           COMPUTE LAYER-R = FUNCTION MIN(1, PETAL-R * SHADE)
           COMPUTE LAYER-G = FUNCTION MIN(1, PETAL-G * SHADE)
           COMPUTE LAYER-B = FUNCTION MIN(1, PETAL-B * SHADE)
           PERFORM ADD-THE-LAYER.

       DROP-THE-PETALS.
           MOVE 0.034 TO LONG-AXIS
           MOVE 0.011 TO SHORT-AXIS
           PERFORM VARYING PETAL-NO FROM 1 BY 1 UNTIL PETAL-NO > 2
               COMPUTE CX = SIDE * (0.14 + 0.13 * PETAL-NO
                      + 0.05 * FORM-SEED)
               COMPUTE CY = 0.012 + 0.006 * PETAL-NO
               COMPUTE ANG = 1.3 + PETAL-NO * 0.9 + FORM-SEED * 3
               PERFORM MEASURE-AN-ELLIPSE
               MOVE 0 TO EDGE
               PERFORM COVER
               COMPUTE LAYER-R = PETAL-R * 0.9
               COMPUTE LAYER-G = PETAL-G * 0.9
               COMPUTE LAYER-B = PETAL-B * 0.9
               PERFORM ADD-THE-LAYER
           END-PERFORM.

       LAY-A-STONE.
           MOVE 0.13 TO LONG-AXIS
           MOVE 0.065 TO SHORT-AXIS
           MOVE 1.5708 TO ANG
           MOVE 0 TO CX
           MOVE 0.04 TO CY
           PERFORM MEASURE-AN-ELLIPSE
           MOVE 0 TO EDGE
           PERFORM COVER
           COMPUTE SHADE = 0.75 + 0.35 * FUNCTION MAX(0,
                  (PY - 0.04) / 0.065)
           COMPUTE LAYER-R = 0.56 * SHADE
           COMPUTE LAYER-G = 0.56 * SHADE
           COMPUTE LAYER-B = 0.53 * SHADE
           PERFORM ADD-THE-LAYER.

       MEASURE-AN-ELLIPSE.
      *    D: about how far PX, PY is outside the ellipse at CX, CY,
      *    LONG-AXIS along the angle ANG (0 is straight up).
           COMPUTE ALONG = (PX - CX) * FUNCTION SIN(ANG)
                  + (PY - CY) * FUNCTION COS(ANG)
           COMPUTE ACROSS = (PX - CX) * FUNCTION COS(ANG)
                  - (PY - CY) * FUNCTION SIN(ANG)
           COMPUTE D = (FUNCTION SQRT((ALONG / LONG-AXIS) ** 2
                  + (ACROSS / SHORT-AXIS) ** 2) - 1) * SHORT-AXIS.

       COVER.
      *    How much of this pixel the shape covers, with an edge one
      *    pixel soft.
           COMPUTE LAYER-A = FUNCTION MAX(0, FUNCTION MIN(1,
                  (EDGE - D) / AA + 0.5)).

       ADD-THE-LAYER.
           IF LAYER-A > 0
               COMPUTE SPARE = LAYER-A + PAINT-A * (1 - LAYER-A)
               COMPUTE PAINT-R = (LAYER-R * LAYER-A + PAINT-R
                      * PAINT-A * (1 - LAYER-A)) / SPARE
               COMPUTE PAINT-G = (LAYER-G * LAYER-A + PAINT-G
                      * PAINT-A * (1 - LAYER-A)) / SPARE
               COMPUTE PAINT-B = (LAYER-B * LAYER-A + PAINT-B
                      * PAINT-A * (1 - LAYER-A)) / SPARE
               MOVE SPARE TO PAINT-A
           END-IF.
