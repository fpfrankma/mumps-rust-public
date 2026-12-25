tperr6 ;
 F I=1:1:20 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
C1 ; function, error in a DO inside, passed on; the function's trap quits without a value
 S X=$$S1 W "f",X Q
S1() N $ET S $ET="W ""h"",$ST S $EC="""" Q" D S1B Q 1
S1B N $ET S $ET="W ""i"",$ST Q" S X=1/0 Q
C2 ; function in a function
 S X=$$S2 W "f",X Q
S2() N $ET S $ET="W ""h"",$ST S $EC="""" Q" S X=$$S1C Q 1
C3 ; error in the trap of an inner level
 S X=$$S3 W "f",X Q
S3() N $ET S $ET="W ""h"",$ST S $EC="""" Q" D S3B Q 1
S3B N $ET S $ET="W ""i"",$ST S X=1/0" S X=1/0 Q
C4 ; error in the trap of an inner function
 S X=$$S4 W "f",X Q
S4() N $ET S $ET="W ""h"",$ST S $EC="""" Q" S X=$$S3C Q 1
C5 ; the trap itself calls a function that fails and passes on
 S X=$$S5 W "f",X Q
S5() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST S $EC="""" Q:ER>1  S X=$$S1C Q" S X=1/0 Q 1
C6 ; the same with DO
 S X=$$S6 W "f",X Q
S6() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST S $EC="""" Q:ER>1  D S1B Q" S X=1/0 Q 1
C7 ; the same, and the function then falls to the implicit end
 S X=$$S7 W "f",X Q
S7() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST S $EC="""" I ER<2 D S1B" S X=1/0 Q 1
C8 ; error in the level called by the trap, handled there
 S X=$$S8 W "f",X Q
S8() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER,$ST S $EC="""" Q:ER>1  D S8B W ""c"" Q" S X=1/0 Q 1
S8B N $ET S $ET="W ""i"",$ST S $EC="""" Q" S X=1/0 Q
C9 ; quit with a value in a do level: which trap handles that
 N $ET S $ET="W ""own"",$ST D ERR Q" D S9 W "back" Q
S9 N $ET S $ET="W ""in"",$ST D ERR Q" N A S A=5 Q 1
C10 ; the same, variables newed there
 N $ET S $ET="W ""own"",$ST,""A"",$G(A) S $EC="""" Q" S A=1 D S10 W "back" Q
S10 N A S A=5 Q 1
C11 ; the same in xecute
 N $ET S $ET="W ""own"",$ST,""A"",$G(A) S $EC="""" Q" S A=1 X "N A S A=5 Q 1" W "back" Q
C12 ; the same in a block
 N $ET S $ET="W ""own"",$ST,""A"",$G(A) S $EC="""" Q" S A=1 D  W "back" Q
 . N A S A=5 Q 1
C13 ; the same in a trap, what about its variables
 N $ET S $ET="W ""out"",$ST,""A"",$G(A) S $EC="""" Q" S A=1 D S13 W "back" Q
S13 N A,$ET S $ET="W ""in"",$ST S $EC="""" Q 1",A=5 S X=1/0 Q
C14 ; the same in a trap, $ecode set
 N $ET S $ET="W ""out"",$ST,""A"",$G(A) S $EC="""" Q" S A=1 D S14 W "back" Q
S14 N A,$ET S $ET="W ""in"",$ST Q 1",A=5 S X=1/0 Q
C15 ; notextrinsic with an open transaction
 N $ET S $ET="W ""out"",$ST,$TL,""A"",$G(A) S $EC="""" Q" S A=1 D S15 W "back" Q
S15 N A,$ET S $ET="W ""in"",$ST,$TL S $EC="""" TC:$TL  Q",A=5 TS ()  Q 1
C16 ; trap changed by the quit is empty: $ztrap
 N $ZT S $ZT="W ""out"",$ST,""A"",$G(A) S $EC="""" Q" S A=1 D S16 W "back" Q
S16 N A,$ZT S $ZT="W ""in"",$ST,""A"",A Q 1",A=5 S X=1/0 Q
C17 ; formal parameters
 N $ET S $ET="W ""out"",$ST,""A"",$G(A) S $EC="""" Q" S A=1 D S17(7) W "back" Q
S17(A) W "p",A Q 1
C18 ; $test after a quit with a value in a block
 N $ET S $ET="W ""out"",$ST,$T S $EC="""" Q" I 1 D  W "back" Q
 . I 0
 . E  Q 1
C19 ; function that quits without a value: whose level, what is left
 N $ET S $ET="W ""out"",$ST,""A"",$G(A) S $EC="""" Q" S A=1,X=$$S19 W "back" Q
S19() N A,$ET S $ET="W ""in"",$ST S $EC="""" Q",A=5 Q
S1C() N $ET S $ET="W ""i"",$ST Q" S X=1/0 Q 1
S3C() N $ET S $ET="W ""i"",$ST S X=1/0" S X=1/0 Q 1
C20 ; goto out of the trap in a function, then quit without a value
 S X=$$S20 W "f",X Q
S20() N $ET S $ET="G T20" S X=1/0 Q 1
T20 W "t" S $EC="" Q
