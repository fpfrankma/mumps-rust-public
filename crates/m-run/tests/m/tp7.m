tp7 S A=1,B=1,C=1,N=0
 TS (A):SERIAL
 S A=2,B=2,C=2,N=N+1
 TS (B)
 S A=3,B=3,C=3
 I N<2 TRE
 W A,B,C,N,$TL,$TR,!
 TC  TC
 S A=1,B=1,C=1,N=0
 TS ():SERIAL
 S A=2,B=2,C=2,N=N+1 K:N=2 B
 TS *
 S A=3,B=3,C=3,D=4
 I N<2 TRE
 W A,B,C,N,$TL,$TR,$D(D),!
 TC  TC
 S A=1,B=1,C=1,N=0
 TS A:SERIAL
 S A=2,B=2,C=2,N=N+1
 W A,B,C,N,$TL,$TR,!
 TS (B)
 S A=3,B=3,C=3
 TC
 S B=5
 W A,B,C,N,$TL,$TR,!
 I N<2 TRE
 TC
 W A,B,C,N,$TL,$TR,!
 Q
