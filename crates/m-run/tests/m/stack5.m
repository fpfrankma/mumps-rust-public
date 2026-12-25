stack5 ;
 S A="W ""x "",$ZL,"" "",$ST,"" "",$ST($ST),"" "",$ST($ST,""PLACE""),""/"",$ST($ST,""MCODE""),!" X A
 X "W ""lit "",$ST,! Q  W ""no"",!" W "after lit",!
 X "D XI2 W $ST,!"
 X:1 "W ""lit2 "",$ST,!" X "W $ST,!" X "F I=1:1:2 W I,$ST,"" "" Q:I=1" X "N Q S Q=1 W $ST" W $D(Q),!
 X "I 0" W $T,! X "S T=1 I 1" W $T,!
 X "G XI3" W "not?",!
 Q
XI3 W "xi3 ",$ST,! Q
XI2 W "xi2 ",$ST,! Q
