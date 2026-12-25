TXQ ; what makes a transaction start again? Run by ask_tx.py. The other job makes its change after our first read.
 ; Locks do the talking, since globals would become part of the transaction: GO tells the other job, DONE tells us.
 D ONE("get; other sets that node","S X=$G(^X(1))","S ^X(1)=2")
 D ONE("get; other kills that node","S X=$G(^X(1))","K ^X(1)")
 D ONE("get of nothing; other sets it","S X=$G(^X(5))","S ^X(5)=1")
 D ONE("$ORDER over a gap; other sets a node in it","S X=$O(^X(3))","S ^X(5)=1")
 D ONE("$ORDER over a gap; other sets below a new node","S X=$O(^X(3))","S ^X(5,1)=1")
 D ONE("$DATA of nothing; other sets below it","S X=$D(^X(5))","S ^X(5,1)=1")
 D ONE("$QUERY; other sets the next node","S X=$Q(^X(3))","S ^X(5)=1")
 D ONE("$INCREMENT; other increments","S X=$I(^X(1))","S X=$I(^X(1))")
 D ONE("get; other sets another global","S X=$G(^X(1))","S ^Y(1)=2")
 D ONE("get; other sets the same value","S X=$G(^X(1))","S ^X(1)=1")
 D ONE("get; other sets it and rolls back","S X=$G(^X(1))","TS  S ^X(1)=2 TRO")
 D ONE("get; other sets it in a transaction","S X=$G(^X(1))","TS  S ^X(1)=2 TC")
 D ONE("only a set; other sets the same node","S ^X(1)=7","S ^X(1)=2")
 D ONE("get, change, get again, no writes","S X=$G(^X(1)),Y=$G(^X(2)) D MEET S X=X_$G(^X(1))","S ^X(1)=2,^X(2)=2")
 D ONE("every try is disturbed","S X=$G(^X(1))","S ^X(1)=$G(^X(1))+1",9)
 Q
ONE(NAME,OURS,THEIRS,TIMES) ;
 N X,TR,MET,I S TIMES=$G(TIMES,1)
 K ^X,^Y,^ZZ S (^X(1),^X(3),^X(9))=1,^Y(9)=1,^ZZ("do")=THEIRS,^ZZ("n")=TIMES
 L +DONE(1) L  J OTHER^TXQ F  Q:$D(^ZZ("up"))  H .01
 S TR=0
 TS (MET):T="BATCH"
 S TR=$TR X OURS D:OURS'["MEET" MEET S ^ZZ("w")=1
 TC
 L  F I=1:1:500 Q:'$D(^ZZ("up"))  H .01
 W NAME,"|restarts ",TR,"|read ",$G(X),"|now ",$G(^X(1)),",",$G(^X(5)),! Q
MEET ; first tries only: let the other job make its change
 Q:$TR'<TIMES  Q:$TR>2
 L +GO($TR+1) L +DONE($TR+1)
 Q
OTHER ;
 N N,I,K S N=^ZZ("n") F I=1:1:N L +DONE(I)
 S ^ZZ("up")=1
 F I=1:1:N D  L -DONE(I)
 . F K=1:1:300 L +GO(I):0 Q:'$T  L -GO(I) H .01
 . Q:K=300  X ^ZZ("do")
 L  K ^ZZ("up") H
