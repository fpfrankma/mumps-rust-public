lock3 ;two jobs and a lock
 L ^A J J1:(OUT="/dev/null":ERR="/dev/null") S P=$ZJOB W P>0
 F I=1:1:200 Q:$G(^R)  H .02
 W " ",^R("try") L  F I=1:1:200 Q:$D(^R("got"))  H .02
 W " ",^R("got") L ^A:0 W " ",$T L ^A(1):0 W " ",$T L ^AB:0 W " ",$T S ^STOP=1 L ^A:5 W " ",$T
 F I=1:1:100 Q:'$ZGETJPI(P,"ISPROCALIVE")  H .02
 W " ",$ZGETJPI(P,"ISPROCALIVE"),!
 Q
J1 L ^A:0 S ^R("try")=$T,^R=1 L ^A S ^R("got")=1 F I=1:1:300 Q:$D(^STOP)  H .02
 Q
