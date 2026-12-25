etrap6 ;
 S $ZS=""
 D ET2
 W "end ec=",$EC,!
 D ET3 W "ET3 ec=",$EC," zs=",$ZS,!
 S $EC=""
 W $$EX(),"<ex ec=",$EC,! S $EC=""
 D EX4 W "EX4 ec=",$EC,!
 D EX5 W "EX5 ec=",$EC,!
 D EX6 W "EX6 ec=",$EC,!
 D XI
 D REC
 D NST
 Q
ET2 N $ET S $ET="W ""et2 "",$ST,"" "",$EC,"" "",$ST(-1),"" "",$ST(1),""/"",$ST(1,""PLACE""),""/"",$ST(1,""ECODE""),""/"",$ST(1,""MCODE""),""/"",$ST(2),""/"",$ST(2,""PLACE""),""/"",$ST(2,""ECODE""),""/"",$ST(2,""MCODE""),! S:$ST<2 $EC="""""
 D ET2B
 W "not here either",!
 Q
ET2B W 1/0,!
 W "nor here",!
 Q
ET3 N $ET S $ET="S $EC="""" W ""cleared "",! "
 D  W "after block",!
 . W UND
 . W "x"
 W "ET3 rest",!
 Q
EX() N $ET S $ET="W ""exet"",! S $EC="""" Q 77"
 W UND
 Q 1
EX4 N $ET S $ET="S $EC="""" G EX4B"
 W UND
 W "no",!
 Q
EX4B W "ex4b ",$ST," ",$ZL,! Q
EX5 N $ET S $ET="W ""ex5 "",$ST,!,UND2"
 D EX5A W "back",! Q
EX5A W UND W "no" Q
EX6 N $ES,$ET S $ET="W ""ex6 "",$ES,"" "",$ST,! S:'$ES $EC="""" Q:$Q """" Q"
 D EX6A W "back",! Q
EX6A D  Q
 . D EX6B
EX6B S $EC=",Uabc," W "no" Q
XI S A="W ""x "",$ZL,"" "",$ST,"" "",$ST($ST),"" "",$ST($ST,""PLACE""),""/"",$ST($ST,""MCODE""),!" X A
 X "W ""lit "",$ST,! Q  W ""no"",!" W "after lit",!
 X "D XI2 W $ST,!"
 X:1 "W ""lit2 "",$ST,!" X "W $ST,!" X "F I=1:1:2 W I,$ST,"" "" Q:I=1" X "N Q S Q=1 W $ST" W $D(Q),!
 Q
XI2 W "xi2 ",$ST,! Q
REC S N=0 N $ET S $ET="S:$ST<5 $EC="""" Q" D R1 W "N=",N," ",$ZS,! Q
R1 S N=N+1 D R1 Q
NST N $ET S $ET="W ""n1 "",$ST,"" "",$EC,! Q"
 D
 . N $ET S $ET="S $EC="""" W ""in "",$ST,! ZG 1"
 . W UND
 W "after n",! Q
