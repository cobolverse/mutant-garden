       IDENTIFICATION DIVISION.
       PROGRAM-ID. STEM.
      * A vertex program, CALLed six times for each plant: the two
      * triangles of the card that BLOOM paints the plant on. One
      * instance is one mutant. PLOTS says where it grows and LOOKS
      * what became of it: STATUS 0 killed, 1 survived, 2 invalid.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WIND                 COMP-1 VALUE 1.
          88 WIND-RANGE        VALUE 0 THRU 4.
       LOCAL-STORAGE SECTION.
       01 PLANT-NO             PIC S9(9) COMP-5.
       01 CORNER-U             COMP-1.
       01 CORNER-V             COMP-1.
       01 SWAY                 COMP-1.
       LINKAGE SECTION.
       01 FRAME.
          05 SCREEN-W          COMP-1.
          05 SCREEN-H          COMP-1.
          05 CLOCK             COMP-1.
          05 CHOSEN            COMP-1.
          05 HOVER             COMP-1.
       01 VERTEX.
          05 VERTEX-NO         PIC S9(9) COMP-5.
          05 INSTANCE-NO       PIC S9(9) COMP-5.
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
       PROCEDURE DIVISION USING FRAME VERTEX PLOTS LOOKS PLACE SKIN
                                KIND FORM.
       PLANT-A-CORNER.
           COMPUTE PLANT-NO = INSTANCE-NO + 1
           PERFORM PICK-THE-CORNER
           MOVE LOOK-STATUS(PLANT-NO) TO KIND-STATUS
           MOVE LOOK-OP(PLANT-NO) TO KIND-OP
           MOVE LOOK-DIM(PLANT-NO) TO KIND-DIM
           MOVE LOOK-HOW(PLANT-NO) TO FORM-HOW
           MOVE PLOT-PHASE(PLANT-NO) TO FORM-SEED
           MOVE 0 TO KIND-PICKED
           IF HOVER = INSTANCE-NO
               MOVE 0.5 TO KIND-PICKED
           END-IF
           IF CHOSEN = INSTANCE-NO
               MOVE 1 TO KIND-PICKED
           END-IF
      *    The wind: survivors stand up in it and sway, the wilted
      *    hardly move.
           COMPUTE SWAY = WIND * (FUNCTION SIN(CLOCK * (1.1
                  + 0.5 * PLOT-PHASE(PLANT-NO))
                  + PLOT-PHASE(PLANT-NO) * 6.2832
                  + PLOT-X(PLANT-NO) * 1.7)
                  + 0.4 * FUNCTION SIN(CLOCK * 0.37
                  + PLOT-X(PLANT-NO) * 0.9))
           IF KIND-STATUS = 1
               COMPUTE FORM-BEND = SWAY * 0.22
           ELSE
               COMPUTE FORM-BEND = SWAY * 0.05
           END-IF
           MOVE CORNER-U TO SKIN-U
           MOVE CORNER-V TO SKIN-V
           COMPUTE PLACE-X = PLOT-X(PLANT-NO) + CORNER-U
                  * PLOT-SIZE(PLANT-NO) * SCREEN-H / SCREEN-W
           COMPUTE PLACE-Y = PLOT-Y(PLANT-NO) + CORNER-V
                  * PLOT-SIZE(PLANT-NO)
      *    How much of the plant one pixel covers, for soft edges.
           COMPUTE FORM-AA = 2.4 / (PLOT-SIZE(PLANT-NO) * SCREEN-H)
           GOBACK.
       PICK-THE-CORNER.
           MOVE -0.62 TO CORNER-U
           MOVE -0.08 TO CORNER-V
           EVALUATE VERTEX-NO
               WHEN 1
                   MOVE 0.62 TO CORNER-U
               WHEN 2
                   MOVE 0.62 TO CORNER-U
                   MOVE 1.02 TO CORNER-V
               WHEN 4
                   MOVE 0.62 TO CORNER-U
                   MOVE 1.02 TO CORNER-V
               WHEN 5
                   MOVE 1.02 TO CORNER-V
           END-EVALUATE.
