args1 ;
 S $ET="W $P($ZS,"","",2,4),! S $EC="""" Q:$Q ""t"" Q"
 D A W ! D A(1) W ! D A(1,2) W ! D A(1,2,3) D A(,2) W ! D A(1,) W ! D A() W !
 K X D R(.X) W $G(X),! K X S X(1)=1 D R(.X) ZWR X
 S X=1,Y=2 D S(.X,.Y) W X,Y,! D S(.X,.X) W X,! D S(X,.X) W X,!
 D N(1) D N^args1(1) W $$V(5),$$V("a",.X),! D V(1) W "x",!
 D A(U) D A(X(9)) D A(.U) W $D(U),!
 D @"A(1)" W ! D @"A"@(1) W !
 Q
A(P,Q) W $D(P),$D(Q),"/",$G(P),$G(Q) Q
R(Z) W $D(Z) S Z=5,Z(2)=2 Q
S(A,B) S A=A+10,B=B+100 Q
N W "n" Q
V(A,B) S A=A_"!" Q A
