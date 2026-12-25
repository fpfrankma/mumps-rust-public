writ1 ;WRITE writes the parts of a concatenation one by one
 N $ET S $ET="W ""|"",$P($ZS,"","",3,3),! S $EC=""""" 
 D A,B,D,E,F,G,H Q
A W "a"_NOPE Q
B W "a"_("b"_NOPE) Q
D S X="""a""_NOPE" W @X Q
E W "a"_$C(65)_1_NOPE Q
F X "W ""a""_NOPE" Q
G W "a"_"b"=NOPE Q
H S A=1 W A_$$S_A," " S A=1 W A_("x"_$$S_A)," " S A=1 X "W A_$$S_A" S A=1,X="A_$$S_A" W " ",@X Q
S() S A=A+10 Q 100
