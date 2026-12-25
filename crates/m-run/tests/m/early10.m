early10 ; a condition as left operand beside a function that uses globals
 F I=1:1:12 S (B,C,X,Y)="" K ^G,^%Z S ^G=0,^%Z(-3)=1 W !,I,": " D @("A"_I) W C," ",$R,!
 Q
A1 S C=.5'!(^%Z(-3)']X)'=($$S(1)) Q
A2 S C=.5!(^%Z(-3)']X)=$$S(1) Q
A3 S C=(^%Z(-3)]X)=$$S(1) Q
A4 S C=^%Z(-3)=$$S(1) Q
A5 S C=(X!^%Z(-3))_$$S(1) Q
A6 S C=(X!^%Z(-3))+$$S(1) Q
A7 S C=(1!^%Z(-3))+$$S(1) Q
A8 S C=(X&^%Z(-3))=$$S(1) Q
A9 S C=(X!$$T(2))=$$S(1) Q
A10 S C=(1!$$T(2))=$$S(1) Q
A11 S C=$$T(2)&^%Z(-3)=$$S(1) Q
A12 S C=(X!^%Z(-3))=^G Q
S(P) W "s" S X=$D(^G(P)) Q 1
T(P) W "t" S X=$D(^G(P,7)) Q 1
