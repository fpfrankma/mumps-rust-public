tperr3 ;
 F I=1:1:21 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
C1 ; what is restored when the level ends
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRE  W ""a"" Q"
 S (A,B)=1 I 1 S X=$D(^Q(5))
 TS (A) S (A,B)=2,^Z=1 I 0 S X=$D(^Q(6)) S X=1/0
 S X=$D(^Q(6)) S X=1/0 Q
C2 ; the same with *
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRE  W ""a"" Q"
 S (A,B)=1 K C
 TS *
 S (A,B,C)=2,^Z=1 S X=1/0 Q
C3 ; variable newed after tstart
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRE  W ""a"" Q"
 S A=1 TS (A)
 N A S A=5 S X=1/0 Q
C4 ; variable newed before tstart
 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRE  W ""a"" Q"
 N A S A=1 TS (A)
 S A=5 S X=1/0 Q
C5 ; tstart in the trap's own text
 N $ET S $ET="S $EC="""" TS ()  S ER=$G(ER)+1 W ""h"",ER,$TR TRE:$TR<2  TC  W ""a"" Q"
 S X=1/0 Q
C6 ; tstart in a level called by the trap
 N $ET S $ET="S $EC="""" D S6 W ""a"" Q"
 S X=1/0 Q
S6 TS ()  S ER=$G(ER)+1 W "s",ER,$TR TRE:$TR<2  TC  Q
C7 ; tstart with $ecode set, in a level called by the trap
 N $ET S $ET="D S6 W ""a"" Q"
 S X=1/0 Q
C8 ; trap left by goto with $ecode set, then trestart
 N $ET S $ET="G T8" TS ()
 S ER=$G(ER)+1 W "b",ER S:ER<3 X=1/0
 W "yes",$EC TC  Q
T8 W "t" TRE:$TR<2  W "no" Q
C9 ; ecode set further in and left over by a goto, no trap around
 N $ET S $ET="G T9" TS () S ER=$G(ER)+1 W "b",ER D:ER<2 S9 W "back",$EC S $EC="" TC  Q
S9 S X=1/0 Q
T9 W "t" TRE  W "no" Q
C10 ; trestart from a level deeper than the trap, tstart outside, $ecode set
 TS () S ER=$G(ER)+1 W "b",ER D:ER<2 S10 W "back" S $EC="" TC  Q
S10 N $ET S $ET="TRE  W ""no"" Q" S X=1/0 Q
C11 ; the same, $ecode cleared
 TS () S ER=$G(ER)+1 W "b",ER D:ER<2 S11 W "back" S $EC="" TC  Q
S11 N $ET S $ET="S $EC="""" TRE  W ""no"" Q" S X=1/0 Q
C12 ; $ztrap and $ecode set
 N $ZT S $ZT="S ER=$G(ER)+1 W ""h"",ER TRE:$TR<2  W ""a"",$TL TC  Q"
 TS ()
 S:$TR<1 X=1/0
 W "yes",$EC TC  Q
C13 ; $ztrap further in, $ecode set
 TS () W "b",$TR D:$TR<1 S13 W "yes",$EC TC  Q
S13 N $ZT S $ZT="S ER=$G(ER)+1 W ""h"",ER TRE:$TR<2  W ""a"",$TL TC  Q" S X=1/0 Q
C14 ; ecode set by hand, no error handled: SET $ECODE in the trap
 N $ET S $ET="S $EC="""" G T14" TS () W "b",$TR S:$TR<1 X=1/0 W "yes" TC  Q
T14 W "t" TRE  Q
C15 ; trap from a block
 N $ET S $ET="S $EC="""" W ""h"" TRE:$TR<2  W ""a"" TRO  Q" TS () W "b",$TR D  W "after" TC  Q
 . S:$TR<1 X=1/0
 . W "blk"
C16 ; tstart in a block, error in the block
 N $ET S $ET="S $EC="""" W ""h"" TRE:$TR<2  W ""a"" TRO  Q" D  W "after",$TL Q
 . TS () W "b",$TR S:$TR<1 X=1/0
 . W "blk" TC
C17 ; two traps: the inner one passes the error on
 N $ET S $ET="S $EC="""" W ""h"",$TL TRE:$TR<2  W ""a"" TRO:$TL  Q" TS () W "b",$TR D:$TR<1 S17 W "after" TC  Q
S17 N $ET S $ET="W ""i"" Q" S X=1/0 Q
C18 ; transaction started further in by a level that ended, tstart level is the trap's
 N $ET S $ET="S $EC="""" W ""h"",$TL TRE:$TR<2  W ""a"" TRO:$TL  Q" D S18 W "after",$TL Q
S18 TS () W "b",$TR S:$TR<1 X=1/0 W "in" TC  Q
C19 ; for loop
 N $ET S $ET="S $EC="""" W ""h"",$TL TRE:$TR<2  W ""a"" TRO:$TL  Q" F J=1:1:3 TS () W "b",J,$TR S:$TR<1 X=1/0 W "in" TC
 Q
C20 Q
T20 S $EC="" W "t" TRE  Q
C21 Q
