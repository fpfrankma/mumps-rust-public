new1 ;
 S A=1,B=2,C=3,A(1)=11
 D N1 W A,B,C,A(1),!
 D N2 W A,B,C,A(1)," ",$D(D),!
 D N3 W A,B,C,A(1)," ",$D(D),!
 D N4 W A,B,C,!
 D N5(.A) W A," ",$G(A(2)),!
 D N6 W A,!
 S X="A,B" D N7 W A,B,!
 D N8(5) W A,B,!
 D
 . N A S A=77
 W A,!
 X "N A S A=8" W A,!
 F I=1:1:2 N A S A=I
 W A,!
 Q
N1 N A S A="x" W $D(A(1)),A," " Q
N2 N  W $D(A),$D(B)," " S D=4,A=9 Q
N3 N (A) W $D(A),$D(B)," " S A=5,D=4 S A(1)=6 Q
N4 N (A,B) S A=1,B="b" S C=9 N C S C=10 Q
N5(A) N A S A=9,A(2)=3 Q
N6 N A,A S A=5 N A S A=6 Q
N7 N @X W $D(A),$D(B)," " S A=0 Q
N8(B) S B=6 N B S B=7 Q
