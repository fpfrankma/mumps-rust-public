tperr12 ;
 F I=1:1:8 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
T(X) S ER=$G(ER)+1 W X,ER,"/",$ST,"/",$TL,"/",$TR,$P($P($ZS,",",3),"-",3)," ",$P($ZS,",",2)," ",$ST(2),$ST(2,"PLACE"),$ST(2,"MCODE")," ",$ST(-1)," " S $EC="" TRO:$TL&(ER>4)  Q
C1 ; other level
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 TS
 S X=1
 D S1
 W "n" Q
S1 TRE  Q
C2 ; same level
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 TS
 S X=1
 TRE  Q
C3 ; $ztrap, other level
 N $ZT S $ZT="D T(""i"") Q:ER>2"
 W "a"
 TS:$TL<1  W "b"
 S X=1
 D:'$D(ER) S1
 W "n" TRO  Q
C4 ; $ztrap, same level
 N $ZT S $ZT="D T(""i"") Q:ER>2"
 W "a"
 TS:$TL<1  W "b"
 S X=1
 TRE:'$D(ER)
 W "n" TRO  Q
C5 ; tstart in an xecute, trestnot further in
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  D S1 W 1"
 W "n" Q
C6 ; tstart in a block
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 D  W "n" Q
 . TS
 . D S1
C7 ; tstart in a line that went elsewhere
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 TS  G T7
T7 S X=1
 D S1 Q
C8 ; in the trap, second time
 N $ET S $ET="D T(""i"") TRE:$TL  Q"
 TS
 D S1 Q
