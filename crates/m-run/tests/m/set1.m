set1 ;
 S A=1,B=A+1,(C,D)=B+1 W A,B,C,D,!
 S (A,B(A),C)=7 W A,B(1),C,!
 S A="a^b^c" S $P(A,"^",2)="X" W A,!
 S $P(A,"^",5)="E" W A,! S $P(A,"^",2,3)="Q" W A,! S $P(A,"^")="first" W A,!
 K Z S $P(Z,",",3)="z" W Z,! S $P(Z,"",1)="e" W Z,!
 S E="abcdef" S $E(E,2,3)="XYZ" W E,! S $E(E)="" W E,! S $E(E,10)="t" W E,! S $E(E,0)="no" W E,!
 S $E(E,3,2)="i" W E,!
 S X="A=5,B=6" S @X W A,B,!
 S X="A" S @X=9 W A,! S X="A(1)" S @X=9 W A(1),! S X="A" S @X@(2,3)=4 W A(2,3),!
 S X="^G(1)" S @X=1,@X@(5)=2 W ^G(1),^G(1,5),!
 S @"A"=1,@"A(1)"=2 W A,A(1),!
 S I=1 S I=2,A(I)=I,I=3,A(I)=I W A(2),A(3),!
 S (A,B)=$G(NOPE,"d") W A,B,!
 S $P(P(1),"^",2)=3,$P(^G(2),"^",2)=4 W P(1),^G(2),!
 S:0 A=5 W A,! S:1 A=5 W A,!
 S A=1,(A,X(A))=5 W $G(X(1)),$G(X(5)),!
 S X="X" S (@X,Y)=3 W X,Y,!
 S A="1^2^3",($P(A,"^",2),B)=9 W A," ",B,!
 S $P(A,"^",0)="no" W A,! S $P(A,"^",4,2)="no" W A,!
 S $P(A,"^",-1,1)="m" W A,!
 Q
