tp2 ;levels, rollback, commit
 S ^A=1 TS  S ^A=2 W $TL TS  S ^A=3 W $TL TRO -1 W $TL,^A TC  W $TL,^A,!
 TS  S ^B(1)=1 TS  S ^B(2)=2 TC  W $TL TRO  W $TL,$D(^B),!
 TS  K ^A S ^C=5 W $D(^A),$O(^%),$D(^C) TRO  W $D(^A),$D(^C),!
 TS ():SERIAL S ^A(1)=1 TS * W $TL TRO 1 W $TL TC  W $TL,^A(1),!
 N $ET S $ET="W $P($ZS,"","",2,9),"" "",$TL,! S $EC="""""
 D A,B,C,D Q
A TC  Q
B TRO  Q
C TS  TRO 5 Q
D TRO  TRE  Q
