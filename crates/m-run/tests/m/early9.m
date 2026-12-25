early9 ; when is the last reference put back
 F I=1:1:26 S (B,C,X,Y,Z)="",Z(0)="" K ^G,^Z,Z S Z(1)="" S ^G=0,^Z(1)=0,^Z(2)=0,^Z(3)=0,X=$D(^Z(3)),X="" W !,I,": " D @("A"_I) W C," ",$R
 W ! Q
A1 S C=(X!^Z(1))_$E("abc",$$W(1))_$$Q() Q
A2 S C=(X!Y)_$E("abc",$$W(1))_$$Q()_^Z(2) Q
A3 S C=(X!Y)_$$W(1)_$S(1:1,1:0)_$$Q()_^Z(2) Q
A4 S C=(X!^Z(1))_Z($$W(1))_$$Q() Q
A5 S C=(X!^Z(1))_$$V($$W(1),1)_$$Q() Q
A6 S C=(X!^Z(1))_$$V($$W(1),1) Q
A7 S C=(X!^Z(1))_$S($$W(1):2,1:1)_$$Q() Q
A8 S C=(X!^Z(1))_($$W(1)+1)_$$Q() Q
A9 S C=(X!^Z(1))_^Z($$W(1))_$$Q() Q
A10 S C=(X!^Z(1))_$O(^Z($$W(2)-1))_$$Q() Q
A11 S C=(X!$E(^Z(1),$$W(1)))_$$Q() Q
A12 S C=(X!(Z(^Z(1)+$$W(1))=5))_$$Q() Q
A13 Q
A14 S C=(X!^Z(1))_$E("abc",$E("12",$$W(1)))_$$Q() Q
A15 S C=(X!^Z(1))_$E("abc",$E("12",$$W(1))_$$Q()+1)_$$Q() Q
A16 S C=(X!^Z(1))_$G(Z($$W(1)))_$$Q() Q
A17 S C=(X!^Z(1))_$J($$W(1),2)_$$Q() Q
A18 S C=(X!^Z(1))_$L($$W(1)_"a")_$$Q() Q
A19 S C=(X!@"Y")_$L($$W(1)_"a")_$$Q() Q
A20 S C=(X!$S(1:^Z(1),1:0))_$L($$W(1)_"a")_$$Q() Q
A21 S C=(X!^Z(1))_($$W(1)?1N)_$$Q() Q
A22 S C=(X!^Z(1))_(X!$$W(1))_$$Q() Q
A23 S C=(X!^Z(1))_-$$W(1)_$$Q() Q
A24 S C=(X!^Z(1))_$E("abc",$I(^G(4)))_$$Q() Q
A25 S C=(X!^Z(1))_$E("abc",$I(Y))_$$Q() Q
A26 S C=(X!^Z(1))_$$W(3)_$E("abc",$I(Y))_$$Q() Q
V(A,B) Q "v"
W(N) S X=$D(^G(N)) Q 1
Q() Q "<"_$R_">"
N() Q "n"
