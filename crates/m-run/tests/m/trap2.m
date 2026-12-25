trap2 ;errors inside handlers, $ECODE, $ZSTATUS
 F Z="A","B","C","D","E","F","G" D W W Z," done",!
 W $ZS,! S $ZS="mine" W $ZS,!
 Q
W N $ET S $ET="W ""outer "",$ST,"" "",$EC,"" "",$ZS,! S $EC=""""" D @Z W "rest",! Q
A N $ET S $ET="W ""a "",$EC,! W UND2" W UND Q
B N $ET S $ET="W ""b "",$EC,! D:$ST<6 B1" W UND Q
B1 W UND3 Q
C N $ET S $ET="G C1" W UND Q
C1 W "c1 ",$EC,! W 1/0 W "no",! Q
D N $ET S $ET="S $EC="""",$EC="",U99,""" W UND Q
E N $ET S $ET="ZZBAD" W UND Q
F S $EC=",U5," W "no" Q
G N $ET S $ET="" W UND Q
