tp4 ;errors and TPQUIT
 N $ET S $ET="W $P($ZS,"","",2,9),"" TL="",$TL,! S $EC="""" TRO:$TL"
 D A,B,C,D,E W "end ",$TL Q
A TS  Q
B TS  S X=$$F TC  Q
F() TS  Q 1
C TS  D  W "no" Q
 . S ^Z=1/0
D TS  X "TS  S A=1" W "no" Q
E TS  S ^Z=1 TRE  Q
