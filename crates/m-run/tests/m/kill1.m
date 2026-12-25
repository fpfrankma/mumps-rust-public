kill1 ;
 S A=1,A(1)=2,A(1,2)=3,B=4,C=5,D=6
 K A(1) W $D(A),$D(A(1)),$D(B),!
 K (B,C) W $D(A),$D(B),$D(C),$D(D),!
 K B,C W $D(B),!
 S A=1,A(1)=2,A(1,2)=3 ZK A(1) W $D(A(1)),! ZWITHDRAW A W $D(A),!
 S B="X(1)",X(1)=1,X(2)=2 K @B W $D(X(1)),$D(X(2)),!
 S B="A,X" K @B W $D(A),$D(X),!
 S ^G=1,^G(1)=2,^G(1,1)=3 K ^G(1) W $D(^G),! ZK ^G W $D(^G),!
 S ^G(1,2)=3 K ^G W $D(^G),!
 S A=1,B=2,C=3 K:0 A K:1 B W $D(A),$D(B),!
 S X="A" K @X W $D(A),!
 S A=1,B=2 S X="(A)" K @X W $D(A),$D(B),!
 S A=1,B=2 K  W $D(A),$D(B),!
 K UND,UND(1,2) W "ok",!
 S A(1)=1 K A(1) W $D(A),!
 Q
