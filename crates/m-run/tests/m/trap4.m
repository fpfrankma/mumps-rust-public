trap4 N $ET S $ET="W $P($ZS,"","",2,9),"" "",$EC,! S $EC="""""
 F L="A","B","C","D","E","F" W L," " D R(L)
 Q
R(L) D @L Q
A S $EC=",U1," Q
B N $ET S $ET="S $EC="",U2,""" S $EC=",U1," Q
C N $ET S $ET="S $EC="",U2,M3,Z4,""" W 1/0 Q
D D ^NO Q
E D NOLAB^trap4 Q
F S X="NOLAB2" D @X
 Q
