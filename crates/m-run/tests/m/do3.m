do3 ;dotted blocks
 S X=1
 I X D  W " after ",$T,!
 . W "in" I 0
 . W $T
 E  W "else?",!
 D  D  W " end",!
 . W "b1 "
 . D
 . . W "c "
 . . Q
 . . W "no"
 . W "b2 "
 . Q:X=1
 . W "no"
 D
 .W "nospace",!
 . ;comment
 .
 . W "still",!
 F I=1:1:3 D
 . Q:I=2
 . W I," "
 . F J=1:1:2 D  Q:J=1
 .. W "j",J," "
 W !
 D  Q:X=1  W "not here"
 . W "last",!
 . . W "skipped deeper",!
 . W "last2",!
 W "no"
