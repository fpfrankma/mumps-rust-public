tp5 ;two jobs add to one counter: conflicts must restart
 S ^N=0 F J=1:1:3 J ADD:(OUT="/dev/null":ERR="/dev/null")
 D ADD F I=1:1:1000 Q:$G(^DONE)=4  H .02
 W ^N," ",$G(^DONE),! Q
ADD N I,X F I=1:1:50 TS () S X=^N,^N(X+1)=$J,^N=X+1 TC
 I $I(^DONE)
 Q
