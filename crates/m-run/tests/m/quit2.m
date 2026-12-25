quit2 ;QUIT rules
 N $ET S $ET="W ""ERR "",$P($ZS,"","",2,9),! S $EC="""" Q:$Q ""e"" Q"
 D A W ! W $$B(),! W $$C(),! D D W ! W $$E(),! D F W ! W $$G(),!
 X "Q 5"
 S X="Q 5" X X
 S X="F I=1:1:2 Q 5" X X
 D GO,GO2 Q
A F I=1:1:3 Q 5
 W "x" Q
B() F I=1:1:3 Q:I=2 5
 W "i",I Q 7
C() F I=1:1:3 D  Q:I=2
 . W I Q
 Q "c"
D D  W "after"
 . Q 5
 Q
E() D  Q 3
 . Q
F X "Q" W "f" Q
G() X "Q 9" W "g" Q 8
GO D  W "after go",! Q
 . W "in " G GOA
GOA W "goa ",$ST,! Q
GO2 G GOB
 W "no" Q
 . W "no"
GOB W "gob",! Q
 . ;x
GOC . W "goc",!
 Q
