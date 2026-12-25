tp3 ;restart with locals
 S (A,B,C)=0,N=0,D(1)=1 TS (A,D):SERIAL S A=A+1,B=B+1,D(1)=D(1)+1,D(2)=1,^X=$G(^X)+1 S N=N+1 W $TR,":",A,B,D(1)," " I $TR<2 TRE
 TC  W ^X,$TR," ",A,B,N,D(1),! 
 S A=0 K E TS * S A=A+1,E=1 I $TR<1 TRE
 TC  W A,E,! S A=0
 TS () S A=A+1 I $TR<1 TRE
 TC  W A,! S X="A",(A,B)=0 TS (@X,B) S A=A+1,B=B+1 TRE:$TR<1  TC  W A,B,!
 S A=0 TS A D S1 TC  W A,$TR,! Q
S1 N Q S Q=1,A=A+1 F I=1:1:2 D S2
 Q
S2 I I=2,$TR=0 S A=A+5 TRE
 Q
