stack7 ;
 F I=1:1:9 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
T(X) S ER=$G(ER)+1 W X,ER,"/",$ST,$P($P($ZS,",",3),"-",3)," ",$ST(-1)," " D U S $EC="" Q
U W $ST(-1) F L=0:1:7 W ",",L,":",$ST(L),".",$ST(L,"PLACE"),".",$ST(L,"ECODE"),".",$ST(L,"MCODE")
 W " " Q
C1 ; $ztrap, three levels
 N $ZT S $ZT="D T(""i"") Q:ER>0"
 D:'$D(ER) S1 W "n" Q
S1 D S2 Q
S2 S X=1/0 Q
C2 ; $etrap, three levels
 N $ET S $ET="D T(""i"") Q"
 D:'$D(ER) S1 W "n" Q
C3 ; $ztrap: a second error in the text
 N $ZT S $ZT="S ER=$G(ER)+1 D:ER=2 T(""i"") Q:ER>2  S X=1/0"
 S X=1/0 W "n" Q
C4 ; $ztrap with goto
 N $ZT S $ZT="G T4"
 S X=1/0 W "n" Q
T4 D T("g") Q
C5 ; $ztrap, no level in between
 N $ZT S $ZT="S ER=1 W $ST(-1),$ST,$ST(3),""."",$ST(3,""PLACE"") S $EC="""""
 S:'$D(ER) X=1/0
 W "n" Q
C6 ; $ztrap: $ecode kept, asked later from deeper
 N $ZT S $ZT="S ER=1"
 S:'$D(ER) X=1/0
 D U S $EC="" Q
C7 ; $etrap: $ecode kept, asked from deeper after a goto
 N $ET S $ET="G T7"
 S X=1/0
T7 D U S $EC="" Q
C8 ; a new trap of the other kind in the handler
 N $ZT S $ZT="G T8"
 S X=1/0
T8 N $ET S $ET="D U S $EC="""" Q" D U S X=1/0
 Q
C9 ; set $ecode
 N $ZT S $ZT="G T4" S $EC=",U1," Q
