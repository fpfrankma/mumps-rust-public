ztrap4 ;$ZTRAP
 S $ZT="W ""zt "",$ZL,"" "",$P($ZS,"","",2,4),! G E1" W 1/0
E1 S $ZT="G E2" D A W "no" Q
A D B W "no" Q
B W NOPE Q
E2 W "e2 ",$ZL," ",$EC,! S $EC="",$ZT="ZG "_$ZL_":E3" D A W "no" Q
E3 W "e3 ",$ZL,! S $ZT="Q" D A W "after",!
 N $ZT S $ZT="" W "[",$ZT,"][",$ET,"]",! Q
