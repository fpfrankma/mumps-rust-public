trap1 ;$ETRAP flow
 S $ZT="" N $ET
 D A W "A done ec=",$EC,! D B W "B done",! D C W "C done",! W $$D(),"=D",! D E W "E done",! D F W "F done",!
 D G W "G done",! D H W "H done",! D I W "I done",! D J W "J done",!
 Q
A S $ET="W ""a"",$ST,! S:$ST<2 $EC=""""" D A1 W "no",! Q
A1 D A2 W "no",! Q
A2 W UND W "no",! Q
B N $ET S $ET="W ""b"",$ST,! S $EC="""" Q" D B1 W "b rest",! Q
B1 W UND W "no",! Q
C N $ET S $ET="G C2" D C1 W "c rest",! Q
C1 W UND Q
C2 W "c2 ",$ST,! S $EC="" Q
D() N $ET S $ET="S $EC="""" Q ""dval""" W UND Q 5
E N $ET S $ET="W ""e"",$ST,! S:$ST=1 $EC=""""" D E1 W "no",! Q
E1 N $ET S $ET="W ""e1"",$ST,!" D E2 W "no",! Q
E2 N $ET S $ET="W ""e2"",$ST,!" W UND W "no",! Q
F N $ET S $ET="D F2 S $EC=""""" W UND W "no",! Q
F2 W "f2 ",$ST," ",$EC,! D F3 W "f2 rest",! Q
F3 W "f3 ",$ST,! Q
G N $ET S $ET="G G2" D G1 W "no",! Q
G1 W UND
 Q
G2 W "g2 ",$ST," " D G3 W "back ",$ST,! S:$ST=1 $EC="" Q
G3 W "g3 " Q
H N $ET S $ET="S $EC="""" W ""h "",$Q,! Q:$Q ""hv"" Q" S X=$$H1() W X,! D H1 W "h rest",! Q
H1() W UND Q 1
I N $ET S $ET="S $EC="""" W ""i "",$ST,!" F I=1:1:3 D I1 W I,!
 W "i rest",! Q
I1 I I=2 W UND
 W "i1 " Q
J N $ET S $ET="S $EC="""" W ""j "",$ST,!" F I=1:1:3 W I W:I=2 UND W "."
 W "no",! Q
