ind4 ;name and subscript indirection
 S A="B",B="C",C="deep",A(1)="B(2)",B(2)="v",B(2,3)="w" W @A,@@A,@A(1),@A@(2),@A(1)@(3),! 
 S G="^G(1)",^G(1)="g",^G(1,2)="h" W @G,@G@(2)," ",$R," ",$D(@G@(3))," ",$R,! S @G@(3,"x")="n" W ^("x")," ",$NA(@G@(3)),!
 S N="@A" W @N," ",$G(@"ZZ","none")," ",$D(@"B(2)"),$O(@"B(2)"),"|",$O(@"B("""")"),"|",$Q(@"B"),!
 S X="A(1,2)",@X=5 W A(1,2) K @X W $D(A(1,2)) S I=3,Y="Q(I)" S @Y=1,I=4,@Y=2 ZWR Q
 S Z="Z(1)" F I=1:1:3 S @Z@(I)=I*I
 ZWR Z S @("B"_1)=1 W B1,! Q
