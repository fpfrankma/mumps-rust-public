naked3 N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because""),! S $EC="""""
 K ^G F I=1:1:21 D @("L"_I) W "|",!
 Q
F() W "F" S A=A+1 Q 1
L1 S ^G(1,1)="11",^G(2,1)="21",A=1 W ^G(A,$$F)
 Q
L2 S X(1,1)="11",X(2,1)="21",A=1 W X(A,$$F)
 Q
L3 W ^G(UND,$$F)
 Q
L4 W X(UND,$$F)
 Q
L5 S A=1 S X(A,$$F)=5 ZWR X
 Q
L6 S A=1 S ^G(A,$$F)=5 ZWR ^G
 Q
L7 S A=1 W $C(A+64,A,$$F),$A($C(A,$$F))
 Q
L8 S A=1 W $S(A=1:A,1:$$F),$$V(A,$$F)
 Q
L9 S A=1 W $$V(UND,$$F)
 Q
L10 S A=1,B(1)=1,B(2)=2 W B(A)_$$F
 Q
L11 S A=1 W $P("a^b^c",A,$$F),$P("a^b^c","^",A,$$F+2)
 Q
L12 S A=1 W $E("abc",A,$$F+1)
 Q
L13 S A=1,B=2 W $D(X(A,$$F)),$O(X(A,$$F)),$Q(X(A,$$F)),$NA(X(A,$$F)),$NA(^X(A,$$F))
 Q
L14 S A=1 D P(A,$$F)
 Q
L15 S A=1 K X(A,$$F) ZWR X
 Q
L16 S A=1 L +^X(A,$$F) ZSHOW "L" L
 Q
L17 S A=1 W $J(A,$$F,A),"|",$FN(A,"",$$F),"|",$TR("abc",A,$$F),"|",$F("abc","c",A)
 Q
L18 S A=1 M X(A,$$F)=X(A,$$F) ZWR X
 Q
L19 S A=1 S X(A)=$$F ZWR X
 Q
L20 S A=1 S ^G(A)=$$F ZWR ^G
 Q
L21 S A=1 S $P(X(A),"^",A)=$$F ZWR X
 Q
V(A,B) Q A_","_B
P(A,B) W A,B Q
