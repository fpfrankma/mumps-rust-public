level1 ;labels on dotted lines, GOTO across levels
 N $ET S $ET="W ""ERR "",$P($ZS,"","",2,9),! S $EC="""" Q"
 D A W "A done",! D B W "B done",! D C W "C done",! D E W "E done",! D F W "F done",!
 Q
A D  W "a end",! Q
 . W "a in",!
 . G A2
A2 W "a2 ",$ST,! Q
B D BL Q
 . W "no",!
BL . W "bl ",$ST,!
 . W "bl2",!
 W "after bl",! Q
C G BL
D Q
E D  W "e end",! Q
 . D  W "e1 end",!
 . . G E3
 . W "e2",!
E3 . W "e3 ",$ST,!
 . W "e4",!
 W "e5",! Q
F X "D F2 W ""x""" W ! Q
F2 W "f2 " D  Q
 . W "blk "
