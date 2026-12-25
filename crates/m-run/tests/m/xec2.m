xec2 ;level and place inside XECUTE
 N $ET S $ET="W ""ERR "",$ST,"" "",$ZS,! S $EC="""""
 D A,B,C,D,E,F,G,H,I,J
 Q
A S X="W 1/0" X X W "no" Q
B X "W 1/0" W "no" Q
C X "W 1/0"
 Q
D X "D SUB(1)" Q
E X "W $ST,""/"",$ZL,"" "",$ST($ST),!"
 Q
F X "W $ST,"" "",$ST($ST),! W $ST"
 W ! Q
G X "N A W $ST,"" "",$ST($ST),!"
 Q
H S X="W $ST,"" "",$ST($ST),"" "",$ST($ST,""PLACE""),"" "",$ST($ST,""MCODE""),!" X X Q
I X "I 1 W $ST,!"
 X "F I=1:1:2 W $ST,!"
 X "D  W $ST,!"
 X "S A=1 W $ST,!"
 X "W $ST,!"
 X "W $$ST(),!"
 X "W ""a"",$ST,! W ""b"",$ST,!"
 X "Q:0  W $ST,!"
 Q
J X "X ""W $ST,!"""
 S X="X ""W $ST,!""" X X
 Q
ST() Q $ST
SUB(X) W UND Q
