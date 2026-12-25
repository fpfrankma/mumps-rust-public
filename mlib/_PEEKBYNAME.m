%PEEKBYNAME(F,R) ;what a database keeps about itself; written for this engine, which knows one of the fields of YottaDB's routine
 ;$$^%PEEKBYNAME("node_local.ref_cnt","DEFAULT") is the number of programs and jobs that have the database open
 I $G(F)="node_local.ref_cnt",$ZCONVERT($G(R),"U")="DEFAULT" Q $VIEW("JOBCOUNT")
 S $ECODE=",U-NO FIELD "_$TR($G(F),",")_" OF REGION "_$TR($G(R),",")_","
 Q ""
