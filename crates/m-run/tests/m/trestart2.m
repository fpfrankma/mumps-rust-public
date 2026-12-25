trestart2 ;TRESTART in blocks, functions, FOR, with NEW and traps
 S X=1,N=0 D A W X,N,! S X=1,N=0 D B W X,N,! D C W ! D E W ! Q
A N X S X=5 TS (X) S X=X+1,N=N+1 D  TC  W X," " Q
 . N X S X=9 I $TR<2 S Z=$$R
 Q
R() TRE
 Q 1
B TS *:SERIAL N X S X=3,N=N+1,Y=1 S:$TR ^OK=$D(Y) TRE:$TR<1  TC  W ^OK,$D(Y)," " Q
C S A=0 F I=1:1:3 TS (A) S A=A+I TRE:$TR<1&(I=2)  TC  W A,","
 Q
E N $ET S $ET="S $EC="""" TRE" S K=0
 TS ()
 S K=K+1 D:K<3 E1
 TC  W K,$TL Q
E1 S Q=1/0
