etrap4 ;setting $ECODE, errors inside handlers
 S $ET="W ""main "",$EC,"" "",$P($ZS,"","",2,4),! S $EC=""""" F L="A","B","C","D","E" W L," " D R(L)
 W "end" Q
R(L) D @L W "back ",! Q
A S $EC=",U1," W "no" Q
B N $ET S $ET="W ""b "",$EC,! S $EC="",U2,""" S $EC=",U1," W "no" Q
C N $ET S $ET="D CT" W 1/0 W "no" Q
CT W "ct ",$EC,! W NOPE W "no" Q
D N $ET S $ET="W ""d "",$EC,! S $EC="""" W NOPE" W 1/0 Q
E N $ET S $ET="" W 1/0 W "no" Q
