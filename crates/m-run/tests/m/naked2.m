naked2 N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because""),! S $EC="""""
 K ^G S X="" F I=1:1:20 D @("L"_I) W "|",!
 Q
L1 S ^G=0 S ^("a")=1
 Q
L2 S ^G=0 W $D(^(1))
 Q
L3 S ^G=0 W $D(^(X))
 Q
L4 S ^G=0 S ^(X)=1
 Q
L5 S ^G(1)=0 W ^(X)
 Q
L6 S ^G=0 W ^(UND)
 Q
L7 S ^G=0 K ^(X)
 Q
L8 S ^G=0 M ^(1)=X
 Q
L9 S ^G=0 S (A,^(1))=1/0
 Q
L10 S ^G=0 S (^(1),A)=UND
 Q
L11 S ^G=0 S A=^("",1)
 Q
L12 S ^G=0 W $G(^(X))
 Q
L13 S ^G=0 W $Q(^(X))
 Q
L14 S ^G=0 S ^(1/0)=1
 Q
L15 S ^G=0 W ^(1,$$F)
 Q
L16 S ^G=0 W ^($$F)
 Q
L17 S ^G=0 S ^(1)=$$F
 Q
L18 S ^G=0 S ^(UND)=1
 Q
L19 S ^G=0 S A=1,$P(^(1),"^",2)=$$F
 Q
L20 S ^G=0 M ^(1)=A
 Q
F() W "F" Q 1
