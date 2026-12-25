tp8 S A=1,B=1,C=1,N=0
 TS (A):SERIAL
 S N=N+1 W A,$G(B),$G(C),$G(D),N," "
 I N=1 S A=2,B=2,C=2
 TS (B)
 I N=1 S A=3,B=3,C=3 TRE
 W A,B,C,N,$TL,$TR,! TRO
 S A=1,B=1,C=1,N=0
 TS ():SERIAL
 S N=N+1 W $G(A),$G(B),$G(C),$G(D),N," "
 I N=1 S A=2,B=2,C=2
 TS *
 I N=1 S A=3,B=3,C=3,D=3 TRE
 W $G(N),! TRO
 S A=1,B=1,C=1,N=0,M=0 K D
 TS (M):SERIAL
 S ^M=$G(^M)+1,M=M+1 W $TR,$G(A),$G(B),$G(C),$G(D),N,M," "
 I '$TR S A=2,B=2,C=2
 TS *
 I '$TR S A=3,B=3,C=3,D=3 K B TRE
 W $G(N),! TRO
 S A=1,B=1,C=1,N=0
 TS (N):SERIAL
 W $TR,A,B,C,N," "
 I '$TR S A=2 TS (A) S A=3 TC  S A=4,B=4,N=4 TRE
 W ! TRO
 S A=1,B=1,C=1,N=0
 TS (A):SERIAL
 W $TR,A,B,C,N," "
 I '$TR S A=2 TS (A) S A=3 TRE
 W ! TRO
 S A=1,B=1,C=1,N=0
 TS A:SERIAL
 W $TR,A,B,C,N," "
 I '$TR S B=2 D X
 W ! TRO
 S A=1,B=1,C=1,N=0
 TS A:SERIAL
 W $TR,A,B,C,N," "
 I '$TR S B=2 D X2
 W ! TRO
 Q
X N B S B=5 TS (B) S B=6 TRE
 Q
X2 N C S C=5 TS (B,C) S B=6,C=7 TRE
 Q
