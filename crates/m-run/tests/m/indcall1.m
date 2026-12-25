indcall1 S $ET="W $P($ZS,"","",2,9),! S $EC="""" Q" D T1,T2,T3,T5,T6 Q
T1 S A="L0^indcall1" D @A@(5) Q
T2 S A="L0^indcall1" D @A@(5):1 Q
T3 S A="L0" D @A@("a""b") Q
T5 S A="L0+1^indcall1" D @A@(5) Q
T6 S A="L2^indcall1" D @A@(5,"x"),@A@(6,-1.5):1 Q
L0(X) W "L0 ",X,! Q
L2(X,Y) W "L2 ",X,Y,! Q
