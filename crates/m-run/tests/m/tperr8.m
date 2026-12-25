tperr8 ;
 F I=1:1:33 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
C1 ; trestnot further in: which level, which place
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL,"" "",$P($ZS,"","",2),"" "",$P($ZS,""TRESTLOC"",2),""A"",A S $EC="""" TRO  Q" S A=1 TS  D S1 W "back" Q
S1 N A S A=2 D S1B Q
S1B N A S A=3
 TRE  W "no" Q
C2 ; the same, trap in the level itself
 S A=1 TS  D S2 W "back" TRO:$TL  Q
S2 N A,$ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL S $EC="""" Q",A=2
 TRE  W "no" Q
C3 ; from a function
 TS  S X=$$S3 W "f",X TRO:$TL  Q
S3() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL S $EC="""" Q 5"
 TRE  W "no" Q 7
C4 ; from a trap, $ecode set, tstart further out without restart
 TS  D S4 W "back",$EC S $EC="" TRO:$TL  Q
S4 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL TRE  W ""after"" Q" S X=1/0 Q
C5 ; quit 1 with a transaction in a do level
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL,$P($P($ZS,"","",3),""-"",3) S $EC="""" TC:ER>1  Q" D S5 W "back" Q
S5 TS ()  Q 1
C6 ; error left by zgoto with $ecode set, then trestart
 N $ET S $ET="ZGOTO "_($ST+1)_":T6" TS () W "b",$TR D:$TR<1 S6 W "yes" TC  Q
S6 S X=1/0 Q
T6 W "t",$ST,$TL,$EC TRE  Q
C7 ; tstart in the first trap, second trap restarts
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TR S $EC="""" TRE:ER=2  TS ()  W ""s"",$TR,ER D:ER<3 S7 TC  W ""e"" TRO:$TL&(ER>4)  Q" S X=1/0 Q
S7 N $ET S $ET="Q" S X=1/0 Q
C8 ; an error after $ecode was emptied in a level called by the trap, transaction outside
 TS () D S8 W "back",$TL TRO:$TL  Q
S8 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL S $EC="""" TRO:ER=3 1 Q:ER>1  D S8B Q" S X=1/0 Q
S8B TS ()  S X=1/0 Q
C9 ; zshow of locks after a level was rolled back
 TS () D S9 ZSH "L":L ZWR L TRO:$TL  Q
S9 N $ET S $ET="S $EC=""""" TS () L +^Z(1):0 S X=1/0 Q
C10 ; zshow of locks after trollback
 TS () L +^Z(1):0 TRO  ZSH "L":L ZWR L Q
C11 ; $reference after a level was rolled back entirely
 D S11 W "R",$R Q
S11 N $ET S $ET="S $EC=""""" S X=$D(^Q(1)) TS () S X=$D(^Q(2)) S X=1/0 Q
C12 ; the same, partly
 TS () S X=$D(^Q(0)) D S12 W "R",$R TRO:$TL  Q
S12 N $ET S $ET="S $EC=""""" S X=$D(^Q(1)) TS () S X=$D(^Q(2)) S X=1/0 Q
C13 ; $reference in the outer trap
 N $ET S $ET="W ""R"",$R S $EC="""" Q" D S13 Q
S13 N $ET S $ET="Q" TS ()  S X=$D(^Q(2)) S X=1/0 Q
C14 ; for loop: quit with a value in a do level
 N $ET S $ET="W ""h"",$ST S $EC="""" Q" D S14 W "back" Q
S14 F J=1:1:3 D  W "x",J
 . Q 1
 W "end" Q
C15 ; quit 1 in the level where the trap is set, trap goes on with goto
 D S15 W "back" Q
S15 N $ET,A S $ET="G T15",A=5 Q 1
T15 W "never" Q
C16 ; the outer trap goes on with goto after quit 1
 N $ET S $ET="S $EC="""" W ""A"",$G(A) G T16" S A=1 D S16 W "back" Q
S16 N A S A=5 Q 1
T16 W "t",$ST,"A",$G(A) N A S A=9 Q
C17 ; quit 1 with parameters by reference
 N $ET S $ET="S $EC="""" W ""h"",$G(P),A G T17" S A=1,P=2 D S17(.A) W "back",A,P Q
S17(P) S P=7 Q 1
T17 W "t",$G(P),A S P=8 Q
C18 ; trestart in a trap of a level above one that has a trap at work
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL S $EC="""" D:ER<2 S18 W ""e"" TRO:$TL&(ER>4)  Q" S X=1/0 Q
S18 TS () S EE=$G(EE)+1 W "s",EE,$TR S:$TR<1 X=1/0 W "ok" TC  Q
C19 ; the same with a trap that restarts
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL S $EC="""" TRE:$TL&(ER<5)  D:ER<2 S18 W ""e"" TRO:$TL&(ER>4)  Q" S X=1/0 Q
C20 ; restart by the trap of a function called in the transaction, tstart in the caller which is in a trap
 N $ET S $ET="S $EC="""" W ""h"" TS ()  S EE=$G(EE)+1 W ""s"",EE,$TR S:$TR<2 X=$$S20 TC  W ""e"" TRO:$TL&(ER>4)  Q" S X=1/0 Q
S20() N $ET S $ET="S $EC="""" W ""i"" TRE  Q 1" S X=1/0 Q
C21 ; tpquit from the end of the routine text in the trap, transaction of two levels
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL S $EC="""" TRO:ER>4  Q" TS () D S21 W "back",$TL TRO:$TL  Q
S21 N $ET S $ET="S ER=$G(ER)+1 W ""i"",ER,$ST,$TL S $EC="""" S:ER>3 X=1/0 Q" TS () S X=1/0 Q
C22 ; quit in a for loop in the trap, open transaction
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL S $EC="""" F J=1:1:3 W ""j"" Q:J=2  TRO:ER>2  Q" TS () S X=1/0 Q
C23 ; halt of a level by tcommit in the trap, then quit
 N $ET S $ET="S $EC="""" TC  W ""c"" Q" TS () S ^Z=3 S X=1/0 Q
C24 ; error in tstart's own argument
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL,$P($P($ZS,"","",3),""-"",3) S $EC="""" Q" TS @UU S X=1 Q
C25 ; tcommit and trollback of an outer transaction in a trap further in
 TS () S ^Z=1 D S25 W "back",$TL TRO:$TL  Q
S25 N $ET S $ET="S $EC="""" W ""h"",$TL TC  Q" S X=1/0 Q
C26 ; trollback of an outer transaction further in, new one started
 TS () S ^Z=1 D S26 W "back",$TL TRO:$TL  Q
S26 N $ET S $ET="S $EC="""" S ER=$G(ER)+1 W ""h"",$TL TRO:ER>3  Q" TRO  TS ()  S ^Z=5 TS ()  S ^Z=6 TC  TC  TS ()  S X=1/0 Q
C27 ; the count of transactions of a level after inner commits
 TS () D S27 W "back",$TL S X=1/0 Q
S27 TC  TS ()  TS ()  TC  Q:$TL<1  N $ET S $ET="S $EC=""""" S X=1/0 Q
C28 Q
C29 Q
C30 ; two in the first trap, inner level passes on
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL S $EC="""" TRO:ER>1  Q:ER>1  TS ()  TS ()  D S7 Q" TS () S X=1/0 Q
C31 Q
C32 Q
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL S $EC="""" TRO:ER>1  Q:ER>1  TS ()  G T32" TS () S X=1/0 Q
T32 D S7 Q
C33 ; trestnot: which line
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL,"" "",$P($ZS,"","",2),"" "",$P($ZS,""TRESTLOC"",2) S $EC="""" TRO  Q"
 TS
 S X=1
 D S33
 Q
S33 TRE  Q
