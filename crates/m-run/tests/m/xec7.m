xec7 ;
 F I=1:1:16 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
T(X) S ER=$G(ER)+1 W X,ER,"/",$ST,"/",$TL,$P($P($ZS,",",3),"-",3)," ",$P($ZS,",",2)," ",$ST(-1)," " S $EC="" Q
C1 ; two texts
 X "W $ST","W $ST"
 Q
C2 ; three
 X "W $ST","W $ST","W $ST"
 Q
C3 ; first has a condition
 X "W $ST":1,"W $ST"
 Q
C4 ; first cannot be put in place
 X "N A W $ST","W $ST"
 Q
C5 ; second cannot
 X "W $ST","N A W $ST"
 Q
C6 ; first is a variable
 S Y="W $ST" X Y,"W $ST"
 Q
C7 ; $ztrap and $stack(-1), plain error
 N $ZT S $ZT="D T(""i"") Q:ER>2"
 S X=1 S:'$D(ER) X=1/0
 W "n" Q
C8 ; the same with $etrap
 N $ET S $ET="D T(""i"") Q"
 S X=1 S:'$D(ER) X=1/0
 W "n" Q
C9 ; $ztrap, error further in
 N $ZT S $ZT="D T(""i"") Q:ER>2"
 D:'$D(ER) S9
 W "n" Q
S9 S X=1/0 Q
C10 ; $ztrap, xecute further in
 N $ZT S $ZT="D T(""i"") Q:ER>2"
 X:'$D(ER) "S X=1/0" W 1
 W "n" Q
C11 ; $ztrap, in a transaction, plain error
 N $ZT S $ZT="D T(""i"") Q:ER>2"
 TS:'$TL  S:'$D(ER) X=1/0
 W "n" TRO  Q
C12 ; $ztrap, trestnot on the line of the tstart
 N $ZT S $ZT="D T(""i"") Q:ER>2"
 TS:'$TL  TRE:'$D(ER)
 W "n" TRO  Q
C13 ; $ztrap, on another line
 N $ZT S $ZT="D T(""i"") Q:ER>2"
 TS:'$TL
 TRE:'$D(ER)
 W "n" TRO  Q
C14 ; $etrap, on another line
 N $ET S $ET="D T(""i"") TRO  Q"
 TS:'$TL
 TRE:'$D(ER)
 W "n" TRO  Q
C15 ; $ztrap, tstart at the end of its line: what runs again
 N $ZT S $ZT="D T(""i"") Q:ER>2"
 W "a"
 TS
 ;
 W "b",$TL
 TRE:'$D(ER)
 W "n" TRO  Q
C16 ; two xecute texts and an error, trap in place
 N $ET S $ET="D T(""i"") Q"
 X "W $ST","S X=1/0"
 W "n" Q
