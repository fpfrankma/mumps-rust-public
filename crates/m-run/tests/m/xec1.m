xec1 ;XECUTE
 X "W 1,!","W 2,!" X:0 "W ""no""" X "W 3,!":1,"W 4,!":0
 S X="S Y=5 W Y,!" X X
 S X="X:Y>0 ""S Y=Y-1 W Y X X""" S Y=3 X X W !
 X "D LAB^xec1 W ""b"",!"
 X "D  W ""after"",!"
 X "" X " " X "W 7 ;comment" W !
 S X="F I=1:1:3 W I",Z="X" X X,@Z W !
 S X="""W 8"",""W 9""" X @X W !
 S A=1 X "N A S A=2 W A" W A,!
 X "S A=3"_" W A" W A,!
 X "W $T(+0),!" 
 X "W $ST,!" S X="W $ST,!" X X
 X "I 1 W ""a"" E  W ""b""" W !
 X "Q" W "q",! X "G LAB" W "g",!
 X "N A S A=7" W A,!
 X "N A S A=7"
 W A,!
 X "S B=1 Q  S B=2"
 W B,!
 Q
LAB W "lab " Q
