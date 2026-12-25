tperr2 ;
 F I=1:1:13 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,ER S $EC=""
 D @("C"_I) W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec"),$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($ZS,",",5,9)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
C1 ; trestart with $ecode set
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER TRE:$TR<2  W ""a"",$TL TC  Q"
 TS ()
 S:$TR<1 X=1/0
 W "yes" TC  W "c" Q
C2 ; the same in a function
 S X=$$F2 W "f=",X Q
F2() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER TRE:$TR<2  W ""a"",$TL TC  Q"
 TS ()
 S:$TR<1 X=1/0
 W "yes" TC  Q 5
C3 ; quit with an open transaction, $ecode set
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER Q"
 TS ()
 S X=1/0
 Q
C4 ; implicit quit
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRO:ER>2 "
 TS ()
 S X=1/0
 Q
C5 ; implicit quit, $ecode set
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER"
 TS ()
 S X=1/0
 Q
C6 ; function with a transaction left open
 S X=$$F6 W "f=",X Q
F6() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL S $EC="""" TRO:ER>2  Q"
 TS ()
 S X=1/0
 Q 5
C7 ; the same with Q 1
 S X=$$F7 W "f=",X Q
F7() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL S $EC="""" TRO:ER>2  Q 1"
 TS ()
 S X=1/0
 Q 5
C8 ; error in a DO from the trap of a level with a transaction
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL S $EC="""" TRO:ER>2  D S8 W ""after"" Q"
 TS ()
 S X=1/0
 Q
S8 S:ER<4 X=1/0 W "s" Q
C9 ; error leaves two levels, both with a transaction
 N $ET S $ET="D ERR Q" TS ()
 D S9 W "back" Q
S9 N $ET S $ET="Q" TS ()
 S X=1/0 Q
C10 ; an inner level without a trap of its own
 TS () S ^Z=1 D S10 W "back",$TL TRO:$TL  Q
S10 TS () S ^Z=2 S X=1/0 Q
C11 ; $ztrap, quit with an open transaction
 N $ZT S $ZT="S ER=$G(ER)+1 W ""h"",ER,$TL TRO:ER>2  Q"
 TS ()
 S X=1/0
 Q
C12 ; restnot in a trap, $ecode set
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL TRE  W ""after"" Q" TS
 S X=1/0
 Q
C13 ; restnot in the trap of an inner level
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL,$ST S $EC="""" TRE:ER<4  W ""after"" TRO:$TL  Q" TS
 D S13 W "back" Q
S13 S:ER<3 X=1/0 Q
