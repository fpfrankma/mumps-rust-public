errfn1 N $ET S $ET="W !,""ERR "",$ZS,"" T="",$T,! S $EC="""" Q:$Q """" Q"
 K ^%Z,^G S (A,B,C,X,Y,Z1,%A)="" S ^G=0 D L K ^%Z,^G
 Q
L ;
 S ^%Z("zz top","001")=1 K Y S C="0" I 0
 D T1 S C=0 K Z1 D T1 K C D T1 D T2 K A D T2 D T3 D T4 D T5 D T6
 Q
T1 S $P(A(2),",",0)=$F($$S0(),123456789012345678,12&(Y))/1.5>+-2.25["ABC" W 1
 Q
T2 W $$S0(),! W 2
 Q
T3 S A=$$S1()+$$S2() W 3
 Q
T4 S A=$$S1()+Y W 4
 Q
T5 S A=$$S2()+(Y+1) W 5
 Q
T6 S A=$F($$S2(),1,Y+1) W 6
 Q
S0(P) S $E(C,2)=$G(C(""))?3N&($S(",,":"1.0",1:+Y)[2)
 S @"%A=-$Q(Z1)'[1E3"
 Q:$Q $G(^%Z(0))
 Q
S1() W "s1" Q UND
S2() W "s2" Q 2
