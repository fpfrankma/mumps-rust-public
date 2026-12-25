SEE ;what a running transaction sees of another job's changes
 D ALL Q
T(T) K ^X,^Y,^Q,^R,^GO,^END S ^X=1 J RUN^SEE(T) F I=1:1:200 Q:$D(^GO)  H .05
 H .5 S ^X=2,^Y=5 F I=1:1:120 Q:$D(^END)  H .05
 W T,": ",$G(^R,"(nothing: still waiting)"),! I '$D(^END) S ^STOP=1 H 1 K ^STOP
 Q
ALL F T=1:1:7 D T(T)
 Q
RUN(T) N $ET S $ET="S ^R=$ZS,^END=1 H"
 D @("A"_T) S ^R=R,^END=1 Q
A1 ;reads something else, waits, then reads X, commits
 S ^GO=1 TS () S A=$G(^Q) H 1.5 S R="X="_^X_" restarts="_$TR TC  Q
A2 ;the same, but rolls back
 S ^GO=1 TS () S A=$G(^Q) H 1.5 S R="X="_^X_" Y="_$G(^Y)_" restarts="_$TR TRO  Q
A3 ;reads nothing first
 S ^GO=1 TS () H 1.5 S R="X="_^X_" Y="_$G(^Y)_" restarts="_$TR TRO  Q
A4 ;reads X before and after the change, rolls back
 S ^GO=1 TS () S A=^X H 1.5 S R="X was "_A_", is "_^X_" restarts="_$TR TRO  Q
A5 ;waits for a change
 S ^GO=1 TS () F I=1:1:60 Q:^X=2  H .1
 S R="X="_^X_" after "_$S(I<60:"some",1:"all")_" looks, restarts="_$TR TRO  Q
A6 ;writes first, then reads another value
 S ^GO=1 TS () S ^Q=1 H 1.5 S R="X="_^X_" Y="_$G(^Y)_" restarts="_$TR TC  Q
A7 ;$ORDER
 S ^GO=1 TS () S A=$D(^Y) H 1.5 S R="Y "_A_" then "_$D(^Y)_" restarts="_$TR TRO  Q
