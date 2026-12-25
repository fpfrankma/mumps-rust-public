goto2 ;
 G A+1
A W "no"
 W "A+1 " G @"B"
 W "no"
B W "B " G C:0,D:1,E
C W "no"
D W "D " G:0 C G ^goto2x:0 G E+$L("a")
E W "no"
 W "E+1 " D F W "back " G X^goto2x
F W "F " G F1
 W "no"
F1 W "F1 " I 1 D  W "after " Q
 . W "in " G F2
F2 W "same level? " Q
#ROUTINE goto2x
goto2x W "no" Q
X W "X " S Y="Z^goto2x" G @Y
Z W "Z " S L="W",R="goto2x" G @L^@R
W W "W",! Q
