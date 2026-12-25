kill2 ;
 S A=1,A(1)=1,A(1,2)=12,A(2)=2,B=3 K A(1) ZWR  W "-",! K A ZWR  W "-",!
 S A=1,A(1)=1,A(2)=2 ZK A ZWR  W "-",! ZK A(1) ZWR  W "-",!
 K  S A=1,B=2,C=3 K (A,C) ZWR  W "-",! K (Q) ZWR  W "-",!
 S A=1,B=2 D R(.A) ZWR  W "-",!
 K  S A(1)=1 D S(.A,.A) ZWR  W "-",!
 K  S A=5 D U(A) ZWR  W "-",!
 S ^G=0,^G(1)=1,^G(1,1)=11,^G(2)=2 K ^G(1) ZWR ^G W $R,! ZK ^G ZWR ^G K ^(3) W $D(^G) K ^G W $D(^G),!
 S X="A",A=1,B=2 K @X W $D(A) S X="A,B" S A=1 K @X W $D(A),$D(B) S X="(B)",A=1,B=2 K @X W $D(A),$D(B),!
 S A=1 K:0 A K:1 A,B W $D(A),$D(B),!
 Q
R(X) K X W $D(X),$D(A) S X=7 W $D(A) K (X) ZWR  Q
S(X,Y) K X(1) W $D(Y) S Y(2)=2 W X(2) K (Y) W $D(X),$D(A),! Q
U(X) K X W $D(A),! Q
