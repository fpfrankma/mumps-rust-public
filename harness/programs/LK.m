LK ; a job waits for a lock inside a transaction while another job commits
 K ^X,^R,^GO,^END S ^X=1 L +^V J RUN^LK F I=1:1:200 Q:$D(^GO)  H .05
 H .5 S ^X=2 L -^V F I=1:1:120 Q:$D(^END)  H .05
 W "lock in TP: ",$G(^R,"nothing"),! K ^X,^R,^GO,^END S ^X=1 L +^V J RUN2^LK F I=1:1:200 Q:$D(^GO)  H .05
 H .5 S ^X=2 L -^V F I=1:1:120 Q:$D(^END)  H .05
 W "write, lock, dump: ",$G(^R,"nothing"),!
 Q
RUN S ^GO=1 TS ():SERIAL L +^V S R="X="_^X_" restarts="_$TR TRO  S ^R=R,^END=1 Q
RUN2 S ^GO=1 TS ():SERIAL S ^VC=1 L +^V S R="X="_^X_","_$O(^V)_" restarts="_$TR TRO  S ^R=R,^END=1 Q
