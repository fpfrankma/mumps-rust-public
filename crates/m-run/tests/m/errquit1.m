errquit1 S N=0 N $ET S $ET="S:$ST<5 $EC="""" Q" D R1 W "N=",N," ",$ZS,! 
 S N=0 D  W "N=",N,! 
 . N $ET S $ET="S $EC="""" Q" D R2 W "N=",N,!
 Q
R1 S N=N+1 D R1 Q
R2 S N=N+1 X "D R2" Q
