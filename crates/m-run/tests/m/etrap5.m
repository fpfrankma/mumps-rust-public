etrap5 ;GOTO from a handler, handler that keeps going
 S $ET="W ""main "",$EC,! S $EC=""""" D A,B,C W "end" Q
A S N=0 N $ET S $ET="G AT"
A1 S N=N+1 I N<4 W 1/0
 W "N=",N,! Q
AT S $EC="" G A1
B N $ET S $ET="S $EC="""" ZG "_$ZL_":B1" D B2 W "no" Q
B1 W "b1 ",$ZL,! Q
B2 D B3 Q
B3 W 1/0 Q
C N $ET S $ET="S $EC="""" X ""W """"in x """",$ST,!""" W 1/0 W "no" Q
