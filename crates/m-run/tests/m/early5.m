early5 ; what a function changes on the right of a condition to its left
 F I=1:1:40 S (B,C,X,Y,Z)="" K ^G,^Z S ^G=0,^Z(1)=0,^Z(2)=0,^Z(3)=0 W !,I,": " D @("A"_I) W C," ",$R
 W ! Q
A1 S C=(X!Y)_$$S() Q
A2 S C=(X!^Z(1))_$$S() Q
A3 S C=(X!Y!Z)_$$S() Q
A4 S C=(X!Y)+$$S() Q
A5 S C=(X!Y)=$$S() Q
A6 S C=(X&Y)_$$S() Q
A7 S X=1,C=(X&Y)_$$S() Q
A8 S C='(X!Y)_$$S() Q
A9 S C=(X!'Y)_$$S() Q
A10 S C=(X!(Y=1))_$$S() Q
A11 S C=(X!(Y+1=2))_$$S() Q
A12 S C=(X!Y)_$I(Y) Q
A13 S C=(X!^Z(1))_$I(^Z(1)) Q
A14 S C=(X!Y)_Y_$$S() Q
A15 S C=X_(X!Y)_$$S() Q
A16 S C=(X!Y)_$$S()_^Z(1) Q
A17 S C=(X!^Z(1))_$$S()_^Z(1) Q
A18 S C=(X!^Z(1))_$$S()_^Z(2) Q
A19 S C=(X!^Z(1))_$$R(5) Q
A20 S C=(X!^Z(1))_$$R(5)_$$R(6) Q
A21 S C=(X!^Z(1))_^Z(2)_$$R(5) Q
A22 S C=(X!Y)_^Z(2)_$$R(5) Q
A23 S C=(^Z(1)!X)_$$R(5) Q
A24 S C=(^Z(1)!^Z(2))_$$R(5) Q
A25 S C=(^Z(1)!^Z(2)!^Z(3))_$$R(5) Q
A26 S X=1,C=(X!^Z(1)!^Z(2))_$$R(5) Q
A27 S C=(X!$G(^Z(1)))_$$R(5) Q
A28 S C=(X!$D(^Z(1)))_$$R(5) Q
A29 S C=(X!$NA(^Z(1)))_$$R(5) Q
A30 S C=(X!$S(1:^Z(1),1:0))_$$R(5) Q
A31 S C=(X!@"^Z(1)")_$$R(5) Q
A32 S C=(X!$O(^Z(1)))_$$R(5) Q
A33 S C=$$R(5)_(X!^Z(1)) Q
A34 S C=$$R(5)_(X!^Z(1))_$$R(6) Q
A35 S C=(X!^Z(1))_$$R(5)_(X!^Z(2)) Q
A36 S C=(X!^Z(1))_$$R(5)_(X!Y) Q
A37 S C=(X!^Z(1)=0)_$$R(5) Q
A38 S C=(X!(^Z(1)=0))_$$R(5) Q
A39 S C=(X!^Z(1))_$O(^G($$R(5))) Q
A40 S C=(X!(X!^Z(1)))_$$R(5) Q
S() S Y=1,^Z(1)=1 S X=$D(^G(1))+1 Q 7
R(N) S X=$D(^G(N)) Q "r"
