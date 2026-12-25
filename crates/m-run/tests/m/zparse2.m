zparse2 ;
 F F="/a/b/c.d","c.d","c","/a/b/",".d","/a/b.c/d","a.b.c" W F,": " F P="NAME","TYPE" W P,"=",$ZPARSE(F,P),"|"
 W ! F F="/a/b/c.d","/a/b/" W $ZPARSE(F,"DIRECTORY"),"|"
 ZSY "mkdir sub" S D=$ZPARSE("") F F="x","","x.q",".q","." F E="sub/y.z","y.z",".z","sub/","nodir/y.z" W !,F," ",E," = " S P=$ZPARSE(F,"",E) W $S(P="":"none",$E(P,1,$L(D))=D:$E(P,$L(D)+1,999),1:"other")
 W ! W $ZSEARCH("/nowhere/*.zzz"),"|",$ZTRNLNM("no_such_name"),"|",$ZTRNLNM("no_such_name","","","","","VALUE"),!
 W $ZGETJPI($J,"ISPROCALIVE"),$ZGETJPI(99999999,"ISPROCALIVE"),!
 Q
