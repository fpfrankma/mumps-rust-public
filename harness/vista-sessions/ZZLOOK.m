ZZLOOK ;what the sessions left behind
 N G,R,Q F G="^DIZ","^DIC(999001)","^DD(999001)","^DD(999001.05)","^DIC(200)","^VA(200,1)","^%ZOSF","^%ZIS(""C"")","^%ZIS(14.5)","^DIBT","^DIPT","^XTV(8989.3)","^%ZIS(14.7)","^ZZTASK","^TMP(""ZZB"")","^TMP(""ZZE"")" D
 . S Q=G,R=$S(G["(":$E(G,1,$L(G)-1)_",",1:G_"(") I $D(@G)#10 W G,"=",@G,!
 . F  S Q=$Q(@Q) Q:$E(Q,1,$L(R))'=R  W Q,"=",@Q,!
 Q
