merge2 ;
 S A(1)=1,A(1,2)=12,A(3,4)=34,B(1)="x",B(1,5)=15 M B(1)=A ZWR B W "-",!
 K B M B=NONE W $D(B) M B(1)=NONE W $D(B),! S A="top" M B=A(3) ZWR B W "-",!
 K C M C(1,2)=A(1) ZWR C W "-",! M A(9)=A(1) ZWR A W "-",!
 K ^G,^H M ^G("a")=A W $R,! ZWR ^G W $R,! M ^H=^G("a",1) ZWR ^H M ^(5)=^G("a",3) W $R,! ZWR ^H
 K D S X="^G(""a"")",Y="D" M @Y=@X ZWR D M @Y@(7)=@X@(3) ZWR D
 K E M E=A,F=E(1),E(1,2)=F ZWR E,F
 S X=^G("a") M ^(1)=^("b") W $R,!
 K A S A(1)=1,A(1,1)=11 S $ET="W $P($ZS,"","",2,9),! S $EC="""""
 D X("M A=A(1)"),X("M A(1)=A"),X("M A(1)=A(1)"),X("M A(1,1)=A(1)"),X("M ^G=^G(""a"")"),X("M ^G(""a"",1,2)=^G(""a"")") ZWR A
 Q
X(L) X L Q
