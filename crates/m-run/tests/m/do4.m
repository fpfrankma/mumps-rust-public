do4 ;extrinsics
 W $$F(3),!,$$F^do4(4),!
 S A=1 W $$SIDE(.A)+A,!
 S A=1 W A+$$SIDE(.A),!
 S A=1 W A_$$SIDE(.A)_A,!
 S A=1 W A+$$SIDE2()+A,!
 I 1 S X=$$TST() W $T,!
 W $$REC(5),!
 W $$NOARG,!
 W $$Q(),!
 S A=2 W $$Q()_$$F(A+1)_$$F($$F(2)),!
 N $ET S $ET="W ""ERR "",$P($ZS,"","",2,3),"" "",$P($ZS,"","",4,9),! S $EC="""" Q:$Q """" Q"
 D E1,E2
 D ARG(1)
 Q
F(N) Q N*N
SIDE(Z) S Z=Z+10 Q Z
SIDE2() S A=A+10 Q 100
TST() I 0
 Q $T
REC(N) Q:N<2 1 Q N*$$REC(N-1)
NOARG() Q "noarg"
Q() Q $Q
ARG(A) W "q=",$Q,! Q
E1 W $$NOVAL(),! W "after",! Q
NOVAL() Q
E2 D VAL W "x",! Q
VAL Q 5
