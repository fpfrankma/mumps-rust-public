lblerr1 N $ET S $ET="W $P($P($ZS,"","",3,9),""-"",3),! S $EC=""""",X=1 F I=1:1:24 W I," " D @("L"_I)
 Q
F() W "F" Q 1
L1 D NOPE(1/0) Q
L2 D NOPE^lblerr1(1/0) Q
L3 D NOPE^NOPE(1/0) Q
L4 D NOPE(U1) Q
L5 D NOPE^lblerr1(U1) Q
L6 D NOPE^NOPE(U1) Q
L7 W $$NOPE(1/0) Q
L8 W $$NOPE^lblerr1(1/0) Q
L9 W $$NOPE^NOPE(1/0) Q
L10 W $$NOPE^NOPE($$F) Q
L11 W $$NOPE^lblerr1($$F) Q
L12 W $$NOPE($$F) Q
L13 X "D NOPE" Q
L14 X "W $$NOPE(U1)" Q
L15 D @"NOPE"(1/0) Q
L16 X "D NOPE(1/0)" Q
L17 D F2(1,2,$$F) Q
L18 D F3($$F) Q
L19 D F2(1,1/0,3) Q
L20 G NOPE Q
L21 G NOPE^NOPE Q
L22 X "G NOPE" Q
L23 D F2(U1) Q
L24 W $$F2(.U2),$D(U2) Q
F2(A,B) S A=1 Q:$Q "" Q
F3 Q
