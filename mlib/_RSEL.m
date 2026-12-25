%RSEL ;choose routines by name; written for this engine from what YottaDB's utility does when it is called
 ;D ^%RSEL        asks for names until an empty line; D SILENT^%RSEL(names[,"SRC"|"OBJ"]) takes one
 ;Result: %ZR is the number of routines and %ZR(name) the folder of each, with a slash at the end
 N %X K %ZR S %ZR=0
ASK W !,"Routine: " R %X:$S($G(DTIME):DTIME,1:99999) E  Q
 I %X="" W ! Q
 I %X="^" K %ZR S %ZR=0 Q
 I %X="?" D HELP G ASK
 I "?D?d"[%X D LIST(.%ZR),TOTAL G ASK
 N %N,%A S %A=$E(%X)'="'" D FIND($S(%A:%X,1:$E(%X,2,999)),"SRC",.%N)
 D LIST(.%N) S %X="" F  S %X=$O(%N(%X)) Q:%X=""  S:%A&'$D(%ZR(%X)) %ZR=%ZR+1 S:%A %ZR(%X)=%N(%X) I '%A,$D(%ZR(%X)) K %ZR(%X) S %ZR=%ZR-1
 D TOTAL G ASK
CALL G %RSEL+3
INIT ;
init Q
SILENT(%X,%K) K %ZR D FIND(%X,$G(%K,"SRC"),.%ZR) Q
TOTAL W !,"Current total of ",%ZR," routine",$S(%ZR=1:"",1:"s"),".",! Q
LIST(%N) N %X S %X="" W ! F  S %X=$O(%N(%X)) Q:%X=""  W:$X>70 ! W %X,?$X\10+1*10
 Q
HELP W !!,"<RET>          to leave",!,"*              for all",!,"rout           for 1 routine",!,"rout1:rout2    for a range"
 W !,"*              for any number of characters",!,"?              for one character, but not as the first"
 W !,"'              in front: removes routines from the list",!,"?D             shows the routines chosen so far"
 Q
FIND(%X,%K,%R) ;the routines that %X stands for, in %R
 N %D,%E,%F,%I,%L,%N,%P,%T,%Z
 S %R=0,%E=$S(%K="OBJ":".o",1:".m"),%F=$P(%X,":"),%T=$P(%X,":",2) S:%X'[":" %T=%F Q:%F=""
 D DIRS(%K,.%D) F %I=1:1:%D S %P=%D(%I)_"/*"_%E,%Z=$ZSEARCH("/none/",7) F  S %N=$ZSEARCH(%P,7) Q:%N=""  D
 . S %N=$ZPARSE(%N,"NAME") S:$E(%N)="_" $E(%N)="%"
 . Q:%N'?1(1"%",1A).AN  Q:$D(%R(%N))  S:'$$IN(%N,%F,%T) %N="" Q:%N=""
 . S %R=%R+1,%R(%N)=%D(%I)_"/"
 Q
IN(%N,%F,%T) ;is %N one of them
 I %F=%T Q $$LIKE(%N,%F)
 I $$LIKE(%N,%F)!$$LIKE(%N,%T) Q 1
 Q %N]]$P($P(%F,"*"),"?")&($P($P(%T,"*"),"?")]]%N)
LIKE(%N,%P) ;does %N fit a pattern with * and ?
 I %P'["*",%P'["?" Q %N=%P
 N %C,%I S %C="" F %I=1:1:$L(%P) S %C=%C_$S($E(%P,%I)="*":".E",$E(%P,%I)="?":"1E",1:"1"""_$E(%P,%I)_"""")
 Q %N?@%C
DIRS(%K,%D) ;folders of $ZROUTINES: "dir", "obj(src src)"; shared libraries have no files
 N %I,%O,%S,%T,%Z S %D=0,%Z=$ZROUTINES,%O=0
 F %I=1:1:$L(%Z," ") S %T=$P(%Z," ",%I) D:%T'=""
 . S %S=%T I %T["(" S %O=1,%S=$P(%T,"(",2) I %K="OBJ" D ADD($P(%T,"("))
 . S %S=$TR(%S,")*") I %K'="OBJ"!'%O D ADD(%S)
 . S:%T[")" %O=0
 Q
ADD(%S) Q:%S=""!(%S?.E1".so")  S %D=%D+1,%D(%D)=%S Q
