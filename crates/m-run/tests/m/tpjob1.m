tpjob1 ;
 K ^C,^D S ^C=0 F I=1:1:4 J W^tpjob1(I)
 F I=1:1:200 Q:$G(^D)=4  H .05
 W ^C," ",$G(^D)," " S N=0,X="" F  S X=$O(^C(X)) Q:X=""  S N=N+1
 W N,!
 Q
W(ME) N I,V F I=1:1:50 TS ():SERIAL S V=^C,^C=V+1,^C(V+1)=ME TC
 S I=$I(^D)
 Q
