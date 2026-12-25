tperr11 ;
 F I=7:1:22 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
T(X) S ER=$G(ER)+1 W X,ER,"/",$ST,"/",$TL,"/",$TR,$P($P($ZS,",",3),"-",3)," " S $EC="" TRO:$TL&(ER>7)  Q
C1 ; trestnot again and again, first from the program
 N $ET S $ET="D T(""i"") TRE:$TL  Q" TS
 TRE  Q
C2 ; first another error
 N $ET S $ET="D T(""i"") TRE:$TL  Q" TS
 S X=1/0 Q
C3 ; other errors between
 N $ET S $ET="D T(""i"") Q:$TL&(ER#2)  TRE:$TL  Q" TS
 TRE  Q
C4 ; goto between
 N $ET S $ET="D T(""i"") G T4" TS
 TRE  Q
T4 TRE:$TL  Q
C5 ; only tpquit
 N $ET S $ET="D T(""i"") Q" TS
 S X=1/0 Q
C6 Q
C7 ; from the program in a loop, trap ends in an inner level
 TS  F J=1:1:7 D S7
 TRO:$TL  Q
S7 N $ET S $ET="D T(""i"") Q" TRE  Q
C8 ; trap in the tstart's level, trestart further in
 N $ET S $ET="D T(""i"") G T8" TS
T8 D S8 Q
S8 TRE:$TL  Q
C9 ; restartable: $trestart grows
 TS ()  W $TR," " TRE:$TR<7  TC  Q
C10 ; what trestnot does to $trestart
 N $ET S $ET="D T(""i"") W ""r"",$TR G T10" TS
 TRE  Q
T10 W $TL,$TR," " TRE:ER<7&$TL  TRO:$TL  Q
C11 ; lock of an outer level
 N $ET S $ET="D T(""i"") TRO:$TL  Q" TS () L +^Q(1):0 TS () L +^Q(2):0 L -^Q(2) W "a" L -^Q(1) W "b" Q
C12 ; lock without argument
 N $ET S $ET="D T(""i"") TRO:$TL  Q" TS () L +^Q(1):0 TS () L  W "b" Q
C13 ; lock of another name replaces
 N $ET S $ET="D T(""i"") TRO:$TL  Q" TS () L +^Q(1):0 TS () L ^Q(2):0 W "b" Q
C14 ; after the commit of the inner level
 N $ET S $ET="D T(""i"") TRO:$TL  Q" TS () L +^Q(1):0 TS () L +^Q(2):0 TC  L  W "b" TRO  Q
C15 ; counted locks
 N $ET S $ET="D T(""i"") TRO:$TL  Q" TS () L +^Q(1):0 TS () L +^Q(1):0 L -^Q(1) W "a" L -^Q(1) W "b" Q
C16 ; zdeallocate
 N $ET S $ET="D T(""i"") TRO:$TL  Q" TS () ZA ^Q(1):0 TS () ZD ^Q(1) W "b" Q
C17 ; trestmax: message, and the level
 N $ET S $ET="W $S($ZS[""TRESTMAX"":$ZS,1:""."") D T(""i"") G T17" TS
 S X=1 D S17 Q
S17 TRE  Q
T17 D:ER<6 S17 TRO:$TL  Q
C18 ; after a commit the count begins again
 N $ET S $ET="D T(""i"") G T18" TS
T18 I ER<4 TRE
 I ER=4 S ER=5 TC  TS
 I ER<7 TRE
 TRO:$TL  Q
C19 ; restarts that worked count too: tstart () and then again without
 N $ET S $ET="D T(""i"") G T19" S K=0 TS ()  W $TR," " TRE:$TR<3  TRO  TS
T19 TRE:ER<7  TRO:$TL  Q
C20 ; trestart with $trestart 4 and then a transaction that cannot
 N $ET S $ET="D T(""i"") TRO:$TL  Q" TS ():(SERIAL)  W $TR," " TRE:$TR<6  W "x" TC  Q
C21 ; tprestnesterr counts?
 N $ET S $ET="G T21" TS ()
 S X=1/0 Q
T21 S ER=$G(ER)+1 W ER,$P($P($ZS,",",3),"-",3),"/",$TR,"/",$TL," " S:ER>5 $EC="" TRE:ER<6  TRO  Q
C22 ; trap in the program: trestnot in another level each time
 TS  F J=1:1:7 X "N $ET S $ET=""D T(""""i"""") Q"" TRE"
 TRO:$TL  Q
