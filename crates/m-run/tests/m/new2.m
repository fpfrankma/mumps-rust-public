new2 ;by reference and aliasing
 S A=1,A(1)=2 D R1(.A) W A,$D(A),!
 K A D R2(.A) W $D(A)," ",$G(A(1)),!
 S A=5 D R3(.A,.A) W A,!
 S A=5 D R4(.A) W $D(A),!
 S A=5,B=6 D R5(.A) W A,B,!
 S A=1 D R6(.A) W A,!
 S A=1 D R7(.A) W A," ",$D(A(1)),!
 S A=1 D R8(.A) W $G(A,"undef"),!
 S A=1 D R9(.A) W $G(A,"undef"),!
 K  S Z=1 D RA(.Q) W $D(Q),! ZWR
 Q
R1(X) K X S X=9 Q
R2(X) S X(1)=4 Q
R3(X,Y) S X=X+1,Y=Y+1 W X,Y," " S A=A+1 W X," " Q
R4(X) K A W $D(X)," " Q
R5(X) N A S A=100,X=7,B=8 W A,X," " Q
R6(X) D R6B(.X) Q
R6B(Y) S Y=Y+1 Q
R7(X) M X=X S X(1)=X Q
R8(X) K (Z) W $D(X) Q
R9(X) N X S X=5 Q
RA(X) S X(1)=1 K X(1) Q
