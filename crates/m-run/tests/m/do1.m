do1 ;DO forms
 D A,B:1,C:0,D+1 W !
 D A^do1,+0^do1:0 W !
 D:1 A,B D:0 A,B W !
 D LAB(1,2),LAB(1),LAB() W !
 N V S V=5 D REF(.V) W V,!
 K V D REF2(.V) W $G(V),"/",$G(V(1)),!
 S V=3 D VAL(V) W V,!
 D FALL W !
 D %X W !
 Q
A W "A " Q
B W "B " Q
C W "C " Q
D W "D0 "
 W "D1 " Q
LAB(X,Y) W $G(X,"u"),"-",$G(Y,"u")," " Q
REF(P) S P=P+1 Q
REF2(P) S P="new",P(1)="sub" Q
VAL(P) S P=99 Q
FALL W "f1 "
FALL2(Z) W "f2 ",$D(Z)," "
 Q
%X W "pct" Q
