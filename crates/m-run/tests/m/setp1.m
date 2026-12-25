setp1 ;SET $PIECE and $EXTRACT, multiple targets
 S A="a^b^c",$P(A,"^",2)="X" W A," " S $P(A,"^",5)="e" W A," " S $P(A,"^",2,3)="new" W A," " S $P(A,"^",0)="no",$P(A,"^",3,2)="no" W A,!
 S B="abc",$E(B,2)="XY" W B," " S $E(B,6)="z" W B,"| " S $E(B)="" W B,"| " S $E(B,2,99)="" W B," " S $E(B,3,2)="no" W B,!
 S $P(C,"^",0)=1 W $D(C) S $P(C,"^",3)="" W $D(C),C," " S $P(D(1),"--",2)="x" W D(1)," " S $E(E,3)="q" W "[",E,"]",!
 S ^G="1,2,3",$P(^G,",",2)=9 W ^G," " S $P(^G(1),",",2)=^G W ^G(1)," ",$R," " S $E(^G,1,2)="" W ^G,!
 S X="A;B;C",$P(X,";")="1",$P(X,";",3)=2 W X," " S (Y,$P(X,";",2),Z(1))="m" W X,Y,Z(1)," " S ($P(X,";"),$P(X,";",3))="t" W X,!
 S X="abc",$P(X,"",2)="z" W X," " S $P(X,"b",2,3)="Q" W X," " S P=1,$P(X,"b",P)=$I(P) W X,P,! 
 S I=1 S A(I)=1,(I,A(I),A(I+1))=I+4 W I,A(1),A(2),$D(A(5))," " S $P(A(I),"x",I)=I W A(5),!
 S @"Q"=1,$P(@"Q",1,2)=5 W Q S X="Q",$E(@X,1)="zz" W Q,! Q
