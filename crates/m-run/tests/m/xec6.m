xec6 ;
 F I=1:1:22 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
T(X) N R S R=$R_"."_$T,ER=$G(ER)+1 W X,ER,"/",$ST,"/",$TL,"/",$TR,$P($P($ZS,",",3),"-",3)," ",$P($ZS,",",2)," A",$G(A,"-")," " S $EC="" Q
C1 ; no transaction, xecute at the end of the line
 N $ET S $ET="D T(""i"") Q"
 X "W $ST S X=1/0 W 1"
 W "n" Q
C2 ; the same, a tstart before the error in it
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "W $ST TS  S X=1/0 W 1"
 W "n" Q
C3 ; tstart outside
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 TS  X "W $ST S X=1/0 W 1"
 W "n" Q
C4 ; tstart and commit in it, then the error
 N $ET S $ET="D T(""i"") Q"
 X "W $ST TS  TC  W $ST S X=1/0 W 1"
 W "n" Q
C5 ; tstart, tcommit in it, no error
 N $ET S $ET="D T(""i"") Q"
 X "W $ST TS  TC  W $ST"
 W "n",$ST Q
C6 ; the xecute has a new
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "N A TS  S X=1/0 W 1"
 W "n" Q
C7 ; new after the tstart
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  N A S X=1/0 W 1"
 W "n" Q
C8 ; followed by a comment
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  S X=1/0 W 1" ; comment
 W "n" Q
C9 ; followed by quit
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  S X=1/0 W 1" Q
 W "n" Q
C10 ; with a postcondition
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X:1 "TS  S X=1/0 W 1"
 W "n" Q
C11 ; two arguments, the first
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  S X=1/0 W 1","W 3"
 W "n" Q
C12 ; two arguments, the last
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "W 3","TS  S X=1/0 W 1"
 W "n" Q
C13 ; in a for loop
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 F J=1:1:2 X "TS  S X=1/0 W 1"
 W "n" Q
C14 ; behind an if
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 I 1 X "TS  S X=1/0 W 1"
 W "n" Q
C15 ; variable text
 N $ET S $ET="D T(""i"") TRO:$TL  Q",Y="TS  S X=1/0 W 1"
 X Y
 W "n" Q
C16 ; the last line of the level
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  S X=1/0 W 1"
C17 ; xecute in a do level: where does the quit go
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 D S17 W "m"
 W "n" Q
S17 X "TS  S X=1/0 W 1"
 W "o" Q
C18 ; error two levels below
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  D S18 W 1"
 W "n" Q
S18 S X=1/0 Q
C19 ; $ztrap
 N $ZT S $ZT="D T(""i"") TRO:$TL  Q"
 X "TS  S X=1/0 W 1"
 W "n" Q
C20 ; restartable
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS ()  S X=1/0 W 1"
 W "n" Q
C21 ; tpquit in it
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS ()  S X=1"
 W "n" Q
C22 ; tstart in the xecute, the trap has a goto
 N $ET S $ET="G T22"
 X "TS ()  S X=1/0"
 W "n" Q
T22 D T("g") TRO  W $ST Q
