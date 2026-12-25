ZZWEB ; what harness/web.py needs to start and stop shabiel's M-Web-Server; nothing of the server itself is changed
 Q
PLAIN ; the server alone
 N I F I=1:1 S X=$T(U+I) Q:X=""  D addService^%webutils($P(X,";",3),$P(X,";",4),$P(X,";",5))
 D resetURLs^%webtest S ^%webhome=$ZTRNLNM("WEBHOME")
 S ^ZZW(1)="one",^ZZW(1,"a")="two"
 Q
VISTA ; a user, the server's FileMan file, then addresses that read VistA's data
 D ^ZZUSER S U="^",DUZ=1,DUZ(0)="@",DUZ("AG")="V",DTIME=60 D DT^DICRW,^%webINIT W !
 D PLAIN
 N I F I=1:1 S X=$T(V+I) Q:X=""  D addService^%webutils($P(X,";",3),$P(X,";",4),$P(X,";",5),$P(X,";",6))
 Q
START D job^%webreq($ZTRNLNM("WEBPORT"),"",$ZTRNLNM("WEBNOGBL"),$ZTRNLNM("WEBUSER"),$ZTRNLNM("WEBNOGZIP")) H .3 W "started",!
 Q
STOP D stop^%webreq W $G(^%webhttp(0,"listener")),!
 Q
LEFT ; the globals that the server left behind, without its log
 K ^%webhttp("log") N G,N F G="^%web","^%webhttp","^%webhome","^web","^ZZW" S N=$Q(@G@("")) F  Q:N=""  W N,"=",$G(@N),! S N=$Q(@N) Q:$P(N,"(")'=G
 Q
U ;
 ;;GET;big;bigoutput^%webapi
 ;;GET;glo;gloreturn^%webapi
 ;;GET;num/{n?1.5N};empty^%webapi
 ;;GET;%webapi/{a}/{b};empty^%webapi
V ;
 ;;GET;fileman/{file}/{iens};F^%webapi
 ;;GET;fileman/{file}/{iens}/{field};FV^%webapi
 ;;GET;private/{file}/{iens};F^%webapi;1
