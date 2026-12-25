ztrap6 ;
 D A W "a ",$ZT,! D B W "b",! D C W "c",! D D W "d",!
 Q
A N $ZT S $ZT="G AT" W 1/0,"no" Q
AT W "AT ",$P($ZS,",",3),$ST,! Q
B N $ZT S $ZT="W ""x"",! S Z=1" S Z=0
 W 1/Z W " again ",Z,! Q
C N $ET S $ET="W ""et"",! S $EC=""""" D  Q
 . N $ZT S $ZT="W ""zt"",$ET,""|"",! G CT" W 1/0
 . W "no"
CT W "CT",! Q
D N $ZT S $ZT="" N $ET S $ET="W ""D "",$P($ZS,"","",3),! S $EC=""""" X "W 1/0" W "after x",! Q
