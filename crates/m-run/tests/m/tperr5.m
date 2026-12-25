tperr5 ;
 F I=22:1:24 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
C1 ; tstart without restart
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL S $EC="""" TRO:ER>3  Q:ER>3  TRE  W ""no"" Q" TS  S ^Z=1 S X=1/0 Q
C2 ; end of the trap without quit, two transactions in the level, one outside
 TS () S ^Z=1 D S2 W "back",$TL TRO:$TL  Q
S2 N $ET S $ET="W ""h"",$TL S $EC=""""" TS () S ^Z=2 TS () S ^Z=3 S X=1/0 Q
C3 ; explicit quit after an own rollback of one
 TS () S ^Z=1 D S3 W "back",$TL TRO:$TL  Q
S3 N $ET S $ET="W ""h"",$TL S $EC="""" TRO -1 Q" TS () S ^Z=2 S X=1/0 Q
C4 ; commit in the trap
 TS () S ^Z=1 D S4 W "back",$TL TC:$TL  Q
S4 N $ET S $ET="W ""h"",$TL S $EC="""" TC  Q" TS () S ^Z=2 S X=1/0 Q
C5 ; zgoto out of a level with a transaction
 D S5 W "no" Q
S5 TS () S ^Z=1 D S5B Q
S5B TS () S ^Z=2 ZGOTO $ST-1:T5
T5 W "z",$ST,$TL TRO:$TL  Q
C6 ; zgoto from a trap
 N $ET S $ET="S $EC="""" ZGOTO "_($ST+1)_":T6" TS () S ^Z=1 D S6 Q
S6 TS () S ^Z=2 S X=1/0 Q
T6 W "z",$ST,$TL TRO:$TL  Q
C7 ; error leaves two levels with transactions, trap further out
 TS () S ^Z=1 D S7 W "back" TRO:$TL  Q
S7 N $ET S $ET="Q" TS () S ^Z=2 D S7B Q
S7B N $ET S $ET="Q" TS () S ^Z=3 S X=1/0 Q
C8 ; the same, implicit quits
 TS () S ^Z=1 D S8 W "back" TRO:$TL  Q
S8 N $ET S $ET="W ""o"",$TL" TS () S ^Z=2 D S8B Q
S8B N $ET S $ET="W ""i"",$TL" TS () S ^Z=3 S X=1/0 Q
C9 ; levels without traps: empty $etrap and $ztrap
 N $ET S $ET="W ""o"",$TL,$ST S $EC="""" TRO:$TL  Q" TS () S ^Z=1 D S9 W "back" Q
S9 S $ET="" TS () S ^Z=2 S X=1/0 Q
C10 ; error in the trap text, transaction in the level
 TS () S ^Z=1 D S10 W "back" TRO:$TL  Q
S10 N $ET S $ET="S X=1/0" TS () S ^Z=2 S X=1/0 Q
C11 ; tpquit of a normal quit, trap gives up
 TS () S ^Z=1 D S11 W "back",$TL TRO:$TL  Q
S11 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL S $EC="""" TC:ER>2  Q" TS () S ^Z=2 Q
C12 ; tpquit in a function with a value
 S X=$$S12 W "f",X,$TL Q
S12() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL S $EC="""" TC:ER>2  Q 3" TS () S ^Z=2 Q 2
C13 ; tpquit in a function, implicit end of the trap
 S X=$$S13 W "f",X,$TL Q
S13() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL S $EC=""""" TS () S ^Z=2 Q 2
C14 ; tpquit from the end of a routine text in xecute
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL S $EC="""" TC:ER>2  Q" X "TS ()  S ^Z=1" W "x",$TL TRO:$TL  Q
C15 ; tpquit in a block
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL S $EC="""" TC:ER>2  Q" D  W "x",$TL TRO:$TL  Q
 . TS () S ^Z=1
C16 ; quit with a value in a do level, in the trap
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$TL S $EC="""" Q:ER>3  Q 1" S X=1/0 Q
C17 ; quit without a value in a function's trap, $ecode empty
 S X=$$S17 W "f",X Q
S17() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST S $EC="""" Q" S X=1/0 Q 1
C18 ; the same, $ecode set
 S X=$$S18 W "f",X Q
S18() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST Q" S X=1/0 Q 1
C19 ; function called from a trap quits without a value
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST S $EC="""" Q:ER>3  S X=$$S19 W ""after"",$ST Q" S X=1/0 Q
S19() W "s",$ST Q
C20 ; the same with an error in the function
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST S $EC="""" Q:ER>3  S X=$$S20 W ""after"",$ST,""x"",X Q" S X=1/0 Q
S20() W "s",$ST S X=1/0 Q
C21 ; function called from a trap fails with an ordinary error, trap in it gives a value
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST S $EC="""" Q:ER>3 $S($Q:8,1:"""") S X=$$S21 W ""after"",$ST,""x"",X Q" S X=1/0 Q
S21() W "s",$ST S X=1/0 Q 1
C22 ; do from a trap, error there with $ecode empty, trap of its own that quits
 N $ET S $ET="S ER=$G(ER)+1 W ""h"" S $EC="""" Q:ER>3  D S22 W ""after"",$ST Q" S X=1/0 Q
S22 N $ET S $ET="W ""i"" Q" S X=1/0 Q
C23 ; restart argument names, inner levels rolled back with their variables
 S A=1 TS (A) S A=2 D S23 W "back",$TL,A TRO:$TL  Q
S23 N $ET S $ET="S $EC=""""" TS (B) S B=5,A=3 S X=1/0 Q
C24 ; lock taken in a level that is rolled back
 TS () D S24 W "back",$TL ZSH "L":L W $O(L("L",""),-1),$G(L("L",2)) TRO:$TL  Q
S24 N $ET S $ET="S $EC=""""" TS () L +^Z(1):0 S X=1/0 Q
