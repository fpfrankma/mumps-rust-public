trap3 ;$ZTRAP
 F Z="A","B","C","D","E","F","G" K UND D W W Z," done ",$ZT,"/",$ET,!
 Q
W N $ET S $ET="W ""outer "",$ST,"" "",$ZS,! S $EC=""""" D @Z W "rest ",$ZT,"/",$ET,! Q
A N $ZT S $ZT="G A2" D A1 W "no",! Q
A1 W UND W "no",! Q
A2 W "a2 ",$ST," ",$ZS,! Q
B N $ZT S $ZT="S UND=5" W UND,! W "b rest",! Q
C N $ZT S $ZT="ZG "_$ZL_":C2" D C1 W "no",! Q
C1 D C3 Q
C3 W UND Q
C2 W "c2 ",$ST," ",$ZL,! Q
D N $ZT S $ZT="W ""d "",$ST,! Q" D D1 W "d rest",! Q
D1 S CNT=$G(CNT)+1 I CNT>3 S CNTX=1 W "stop",! Q
 W UND Q
E N $ZT S $ZT="" W UND W "no",! Q
F N $ZT S $ZT="W 1" W $ET,"/",$ZT,! S $ET="W 2" W $ET,"/",$ZT,! Q
G N $ZT S $ZT="G G1^"_$T(+0) X "W UND" W "no" Q
G1 S G1=$G(G1)+1 W "g1 ",$ST,! ZG:G1>2 1 Q
