argcnt1 ;
 S $ET="W $ST,"" "",$P($ZS,"","",2,4),! S $EC="""" Q:$Q ""t"" Q"
 D A1 W "back",! D B1 W "back2",! W $$C1,!
 S X=$$D(1,2) W X,!
 D S W "S",!
 Q
A1 D A(1,2,3) W "after A",! Q
B1 N $ET S $ET="W ""new "",$ST,"" "",$P($ZS,"","",2,3),! S $EC=""""" D A(1,2,3) W "after B",! Q
C1() Q $$D(1,2)_"c"
D(A) Q 5
S N $ET S $ET="ZSHOW ""S"" S $EC=""""" D A(1,2,3) W "after S",! Q
A(P,Q) W $D(P),$D(Q),"/",$G(P),$G(Q) Q
