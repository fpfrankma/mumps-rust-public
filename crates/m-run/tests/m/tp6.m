tp6 ;what a transaction sees, naked, locks and $ZTRAP inside
 S ^A(1)=1,X=^A(1) TS () S ^(2)=2 W ^A(2)," ",$O(^A(1)),$O(^A("")) K ^A(1) W $O(^A("")),$D(^A(1)) S:$TR=0 ^(3)=3 TRE:$TR=0  W " ",$D(^(3)) TC  W ^A(2),$D(^A(1)),!
 TS () L +^L W $TR ZSHOW:$TR=1 "L" TRE:'$TR  TC  L
 TS () S ^B=$I(^C) W ^C TRO  W $D(^C)
 TS  M ^M=^A S ^M(9)=1 W " ",$Q(^M),$Q(^M(2)),$O(^M(""),-1) TC  ZWR ^M
 Q
