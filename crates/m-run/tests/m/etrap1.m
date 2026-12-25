etrap1 ;NEW $ETRAP and levels
 S $ET="D T(""outer"")"
 D A W "back ",$EC,"|",! D B W "back2 ",$EC,"|",! D C W "back3",!
 S X=$$F(1) W "f=",X,! S X=$$F(2) W "f=",X,!
 Q
T(X) W X," ",$ST," ",$EC," ",$P($ZS,",",2,3),! S $EC="" Q
A N $ET W "[",$ET,"]" S $ET="D T(""a"")" W NOPE W "no" Q
B N $ES,$ET S $ET="G T1" W $ES D B1 W "no" Q
B1 W $ES S A=1/0 W "no" Q
T1 W "t1 ",$ES," ",$ST,! S:'$ES $EC="" Q:$Q -1 Q
C D C1 W "c" Q
C1 W 1/0 W "no" Q
F(X) N $ET S:X=1 $ET="S $EC="""" Q 7" S:X=2 $ET="S $EC="""" Q $$G()" W NOPE Q 0
G() Q "g"
