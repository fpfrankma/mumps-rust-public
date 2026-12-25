trestart3 ;
 D E W "|",$TL,$TR,! TRO:$TL  D H W "|",$TL,$TR,! TRO:$TL  D Z W "|",$TL,$TR,! TRO:$TL  D R W "|",$TL,$TR,! TRO:$TL
 S ^G=0 D W W "|",$TL,$TR,"g",^G,! TRO:$TL  W ^G,!
 Q
E N $ET S $ET="S $EC="""" W ""h"" TRE  W ""after""" S K=0 TS () S K=K+1 W "K",K I K<3 S Q=1/0
 TC  W K,$TL Q
H N $ET S $ET="S $EC="""" W ""h"" TRE:$TR<2  W ""x"" TC" S K=0
 TS ()
 S K=K+1 W "K",K,"r",$TR S:K<9 Q=1/0
 W "no"
 Q
Z N $ZT S $ZT="S $EC="""" W ""h"" TRE:$TR<2  W ""x"" TC  Q" S K=0
 TS ()
 S K=K+1 W "K",K,"r",$TR S:K<9 Q=1/0
 W "no" Q
R N $ET S $ET="G RT" S K=0
 TS ()
 S K=K+1 W "K",K,"r",$TR S:K<3 Q=1/0
 W "ok" TC  Q
RT S $EC="" W "h" TRE:$TR<4  W "gave up" TRO  Q
W N $ET S $ET="S $EC="""" TRE" S K=0
 TS () S ^G=^G+1,K=K+1 W "K",K I K<3 S Q=1/0
 TC  W "done" Q
