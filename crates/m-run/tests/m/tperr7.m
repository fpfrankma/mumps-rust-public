tperr7 ;
 F I=1:1:19 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
IN N $ET S $ET="W ""i"",$ST Q" S X=1/0 Q
C1 ; second trap of a function gives a value
 S X=$$S1 W "f",X Q
S1() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q S $EC="""" Q:ER>1 5 D IN W ""c"" Q 6" S X=1/0 Q 1
C2 ; second trap calls and goes on
 S X=$$S2 W "f",X Q
S2() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q S $EC="""" D:ER<4 IN W ""c"" Q" S X=1/0 Q 1
C3 ; second trap goes elsewhere with goto
 S X=$$S3 W "f",X Q
S3() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q S $EC="""" D:ER<2 IN G T3" S X=1/0 Q 1
T3 W "t",$ST,$Q Q
C4 ; the same, quit with a value
 S X=$$S4 W "f",X Q
S4() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q S $EC="""" D:ER<2 IN G T4" S X=1/0 Q 1
T4 W "t",$ST,$Q Q 9
C5 ; error in the second trap, own error after goto
 S X=$$S5 W "f",X Q
S5() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q S $EC="""" D:ER<2 IN Q:ER>2  G T5" S X=1/0 Q 1
T5 W "t",$ST,$Q S X=1/0 Q 9
C6 ; first trap left by goto, then an inner level passes an error on
 S X=$$S6 W "f",X Q
S6() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q S $EC="""" Q:ER>1  G T6" S X=1/0 Q 1
T6 W "t" D IN Q 9
C7 ; do level instead of a function: quit with a value in the second trap
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q S $EC="""" Q:ER>2  Q:ER>1 5 D IN Q" S X=1/0 Q
C8 ; second trap, transaction open
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL S $EC="""" TC:ER>3  Q:ER>1  D IN Q" TS ()  S X=1/0 Q
C9 ; second trap, tstart in the level, trestart
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL S $EC="""" TC:ER>3  TRE:ER>1  D IN Q" TS ()  S X=1/0 Q
C10 ; the inner level passes on with $ecode set, trap keeps it set
 S X=$$S10 W "f",X Q
S10() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q S:ER<2 $EC="""" Q:ER>1  D IN Q" S X=1/0 Q 1
C11 ; $ztrap: function
 S X=$$S11 W "f",X Q
S11() N $ZT S $ZT="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q Q:ER>1  D IN W ""c"" Q" S X=1/0 Q 1
C12 ; $ztrap quits a function without a value
 S X=$$S12 W "f",X Q
S12() N $ZT S $ZT="W ""h"",$ST,$Q Q" S X=1/0 Q 1
C13 ; trap from an xecute called by the trap
 S X=$$S13 W "f",X Q
S13() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q S $EC="""" Q:ER>1  X ""N $ET S $ET=""""Q"""" S X=1/0"" W ""c"" Q" S X=1/0 Q 1
C14 ; two functions deep, trap twice in both
 S X=$$S14 W "f",X Q
S14() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q S $EC="""" Q:ER>1  S X=$$S14B W ""c"" Q" S X=1/0 Q 1
S14B() N $ET S $ET="S EE=$G(EE)+1 W ""j"",EE,$ST,$Q S $EC="""" Q:EE>1  D IN W ""d"" Q" S X=1/0 Q 1
C15 ; place and stack in the second trap
 S X=$$S15 W "f",X Q
S15() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q,$ST($ST,""PLACE""),$P($ZS,"","",2),$ST(-1) S $EC="""" Q:ER>1  D IN Q" S X=1/0 Q 1
C16 ; xecute level instead of function
 X "N $ET S $ET=""S ER=$G(ER)+1 W """"h"""",ER,$ST,$Q S $EC="""""""" Q:ER>1  D IN Q"" S X=1/0" W "x" Q
C17 ; third trap in a function by a direct error
 S X=$$S17 W "f",X Q
S17() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q S $EC="""" Q:ER>2  G:ER=2 T17 D IN Q" S X=1/0 Q 1
T17 S X=1/0 Q
C18 ; error in the text of the second trap
 S X=$$S18 W "f",X Q
S18() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$Q S $EC="""" S:ER>1 X=1/0 D IN Q" S X=1/0 Q 1
C19 ; tpquit twice, then nothing returned
 S X=$$S19 W "f",X Q
S19() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST,$TL S $EC="""" TC:ER>2  Q:ER>1  D IN Q" TS ()  S X=1/0 Q 1
