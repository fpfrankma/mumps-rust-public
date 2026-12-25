early11 ; does a function change the condition to its left
 F I=1:1:14 S (B,C,X,Y)="" K ^G,^%Z S ^G=0,^%Z(-3)=0 W !,I,": " D @("A"_I) W C," ",$R,!
 Q
A1 S C=(X!Y)_$$S() Q
A2 S C=(X!^%Z(-3))_$$S() Q
A3 S C=(X&^%Z(-3))_$$S() Q
A4 S C='(X!Y)_$$S() Q
A5 S C=(X!Y)+(Y!X)_$$S() Q
A6 S C=X_$$S() Q
A7 S C=^%Z(-3)_$$S() Q
A8 S C=(X=Y)_$$S() Q
A9 S C=(X!Y)_"-"_$$S() Q
A10 S C=$S(X!Y:5,1:6)_$$S() Q
A11 S C=(X!Y)_$I(X) Q
A12 S C=(X!^%Z(-3))_$I(^%Z(-3)) Q
A13 W (X!Y)_$$S()," " Q
A14 S C=$E("ab",(X!Y)+1,$$S()) Q
S() S X=1,^%Z(-3)=1 S X=$D(^G(1))+1 Q 7
