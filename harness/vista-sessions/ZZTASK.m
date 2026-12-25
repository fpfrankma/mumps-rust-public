ZZTASK ;small tasks for the TaskMan session, and what the session asks about them
 Q
ONE ;what a task knows about itself
 S ^ZZTASK("one")=$G(A)_"/"_$G(DUZ)_"/"_($G(ZTSK)>0)_"/"_$G(ZTDESC)_"/"_($G(IO)="")_"/"_$D(B),ZTREQ="@" Q
CNT ;one of many
 L +^ZZTASK("n"):20 S ^ZZTASK("n")=$G(^ZZTASK("n"))+1 L -^ZZTASK("n") S ZTREQ="@" Q
ERR ;an error
 S ^ZZTASK("err")=1 S X=1/0 Q
OUT ;prints
 U IO W "Printed by a task",!,"in two lines",! S ^ZZTASK("out")=1,ZTREQ="@" Q
RES ;one at a time, behind a resource device
 L +^ZZTASK("in"):20 S ^ZZTASK("in")=$G(^ZZTASK("in"))+1 S:^("in")>1 ^ZZTASK("together")=1 L -^ZZTASK("in") H .3
 L +^ZZTASK("in"):20 S ^ZZTASK("in")=^ZZTASK("in")-1,^ZZTASK("res")=$G(^ZZTASK("res"))+1 L -^ZZTASK("in") S ZTREQ="@" Q
CHAIN ;queues another one
 S ^ZZTASK("chain")=$$Q("ONE")>0,ZTREQ="@" Q
DEV ;two devices: a file and a resource with one slot
 N H,N S H=$O(^%ZIS(1,"B","HFS",0)),N=$O(^%ZIS(1,"@"),-1)+1
 M ^%ZIS(1,N)=^%ZIS(1,H) S $P(^%ZIS(1,N,0),"^",1,2)="ZZFILE^zzout.txt",^(1)="File for the test^^^^0^0",^("IOPAR")="(newversion)",^%ZIS(1,"B","ZZFILE",N)="",^%ZIS(1,"C","zzout.txt",N)=""
 S N=N+1,^%ZIS(1,N,0)="ZZRES^ZZRES",^%ZIS(1,N,"TYPE")="RES",^%ZIS(1,N,"SUBTYPE")=^%ZIS(1,H,"SUBTYPE"),^%ZIS(1,N,1)="Resource for the test^^^^^^^^^1"
 S ^%ZIS(1,"B","ZZRES",N)="",^%ZIS(1,"C","ZZRES",N)="" Q
CLEAN ;an empty schedule, and the parameters of this machine
 K ^ZZTASK,^%ZTSCH,^%ZTSK S ^%ZTSK(-1)=100,^%ZTSCH("RUN")="",^%ZIS(14.7,2,3)="0^1"
 S ^%ZIS(14.7,2,0)="PLA:gtm_sysid^^N^^^0^20^1^G^^0^5",^%ZIS(14.7,"B","PLA:gtm_sysid",2)="" Q
SHOW(F) ;a file
 N L O F:READONLY F  U F R L Q:$ZEOF  U $P W "[",L,"]",!
 C F:DELETE U $P Q
LONG ;runs until it is asked to stop
 N I S ^ZZTASK("long")="running" F I=1:1:300 H .1 I $$S^%ZTLOAD S ^ZZTASK("long")="asked to stop",ZTSTOP=1 Q
 Q
Q(L,T,IO) ;queue one; T seconds from now
 N ZTRTN,ZTDTH,ZTIO,ZTDESC,ZTSAVE,ZTSK,A,B S A="hello",ZTSAVE("A")="",ZTRTN=L_"^ZZTASK",ZTDTH=$$HADD^XLFDT($H,0,0,0,+$G(T)),ZTIO=$G(IO),ZTDESC="Task "_L D ^%ZTLOAD Q $G(ZTSK)
W(N,V) ;wait until ^ZZTASK(N) is V
 N I F I=1:1:300 Q:$G(^ZZTASK(N))=V  H .1
 W "[",N,": ",$G(^ZZTASK(N)),"]",! Q
UP(V) ;wait until TaskMan runs or not
 N I F I=1:1:300 Q:$$TM^%ZTLOAD=V  H .1
 W "[TaskMan ",$$TM^%ZTLOAD,"]",! Q
END(N) ;wait until the task has ended, then its status
 N I,ZTSK F I=1:1:150 K ZTSK S ZTSK=N D STAT^%ZTLOAD Q:$G(ZTSK(1))>2!'$G(ZTSK(0))  H .1
 W "[",$G(ZTSK(0)),"/",$G(ZTSK(1)),"/",$G(ZTSK(2)),"/",$P($G(^%ZTSK(N,.1)),"^",3),"]",! Q
LIST ;what is left of the tasks from this routine; VistA's own come and go
 N N S N=0 F  S N=$O(^%ZTSK(N)) Q:'N  I $P($G(^%ZTSK(N,0)),"^",2)="ZZTASK" W $P($G(^%ZTSK(N,0)),"^",1,2)," | ",$P($G(^%ZTSK(N,.03)),"^")," | ",$P($G(^%ZTSK(N,.1)),"^"),!
 Q
