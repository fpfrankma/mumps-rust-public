stack4 ;
 W "zl=",$ZL," st=",$ST," es=",$ES," q=",$Q,!
 D A1 X "W ""x "",$ZL,"" "",$ST,"" "",$ST($ST),"" "",$ST($ST,""PLACE""),""/"",$ST($ST,""MCODE""),!"
 W $$F(1),!
 D
 . W "blk ",$ZL," ",$ST," ",$ST($ST)," ",$ST($ST,"PLACE"),!
 F I=0:1:$ST W I," ",$ST(I)," ",$ST(I,"PLACE")," ",$ST(I,"MCODE"),!
 W "ztrap resume",!
 S CNT=0
 D ZT
 W "after ZT",!
 D ET
 W "after ET ec=",$EC,!
 S $EC="" D ET2
 W "end",!
 D ET3 W "ET3 ec=",$EC," zs=",$ZS,!
 S $EC=""
 W $$EX(),"<ex",! S $EC=""
 D REC
 Q
A1 W "do ",$ZL," ",$ST," ",$ST($ST)," ",$Q,! Q
F(X) W "ex ",$ZL," ",$ST," ",$ST($ST)," ",$Q," t=",$T,! Q 5
ZT N $ZT S $ZT="W ""trap "",$ZL,"" "",$ST,"" "",$EC,"" "",$ZS,! S CNT=CNT+1 S:CNT>2 Q=1"
 W "before ",CNT,! W Q,! W "rest of line",!
 W "next line",!
 Q
ET N $ET S $ET="W ""et "",$ZL,"" "",$ST,"" "",$EC,"" "",$ZS,"" "",$ST(-1),! "
 W UND,!
 W "not here",!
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
EX() N $ET S $ET="W ""exet"",! Q 77"
 W UND
 Q 1
REC S N=0 N $ET S $ET="S:$ST<5 $EC="""" Q" D R1 W "N=",N," ",$ZS,! Q
R1 S N=N+1 D R1 Q
