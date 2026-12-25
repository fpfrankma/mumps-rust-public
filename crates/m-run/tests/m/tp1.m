tp1 ;transactions and restart
 N $ET S $ET="W ""ERR "",$P($ZS,"","",2,9),! S $EC="""" TRO:$TL"
 D A,B,C,D,E,F,G,H,I,J,K,L,M,N,O Q
A S A=1,B=2 TS (A):S  S ^X=$TR,A=A+1,B=B+1 W A,B,$TL,$TR," " TRE:$TR<2  TC  W ^X,$TL,! Q
B S A=1,B=2 TS *  S A=A+1,B=B+1 W A,B," " TRE:$TR<1  TC  W $TL,! Q
C S A=1 TS ()  S A=A+1 W A," " TRE:$TR<1  TC  W ! Q
D TS  W $TL TS  W $TL S ^X=5 TRO -1 W $TL,$G(^X) TRO  W $TL,$G(^X),! Q
E TS  TRE  Q
F TS ():S  D F2 W "F ",$TL,! TC:$TL  Q
F2 W "in",$TR," " TRE:$TR<1  Q
G D G2 W "G ",$TL,! TC:$TL  Q
G2 TS ()  Q
H TC  Q
I TRO  W "no err",! Q
J F I=1:1:3 TS (I)  W I,$TR," " S I=I+0 TRE:$TR<1  TC
 W ! Q
K S K=1,K(1)=2 TS (K)  K K S K(3)=4 TRE:$TR<1  ZWR K TC  Q
L S X=$$L2() W X," ",$TL,! TC:$TL  Q
L2() TS ()  Q 5
M TS ()  N A S A="new" TRE:$TR<1  W A TC  W " ",$G(A),! Q
N TS ()  S X=$$N2() TC  W X,! Q
N2() TRE:$TR<1  Q "x"_$TR
O TS (A,B):(S:T="BATCH")  W $TL TC  W $TL,! S ^Z=1 TS  S ^Z=2 TRO  W ^Z,! TS  S ^Z=3 TS  S ^Z=4 TC  W $TL,^Z TRO  W ^Z,! Q
