quit1 ;
 D A W "back",!
 F I=1:1:3 D B
 W !
 X "W ""x"" Q  W ""no""" W " xb",!
 X "F I=1:1:3 W I Q:I=2" W " xc",!
 F I=1:1:3 X "W I Q" W "."
 W !
 F I=1:1:3 X:I'=2 "W I" W "."
 W !
 D  W "blk",!
 . F I=1:1:3 Q:I=2  W I
 . W "t"
 S X=0 F I=1:1:3 Q:X  S X=1 F  Q
 W I,!
 Q:0  W "here",! Q:1  W "no"
A Q
B Q:I=2  W I Q
