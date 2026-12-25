tperr1 ; what an error does inside an error trap, and TRESTART, QUIT and ROLLBACK there. On both engines: harness/oracle.py
 F I=1:1:34 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,ER S $EC=""
 D @("C"_I) W " | ",$TL,$TR,$S($EC="":"",1:"ec"),$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
ERR W " ERR ",$P($P($ZS,",",3),"-",3)," ",$TL,$TR,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
C1 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" Q:ER>3  S X=1/0 W ""after"" Q" S X=1/0 W "no" Q
C2 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER Q:ER>3  S X=1/0 W ""after"" S $EC="""" Q" S X=1/0 W "no" Q
C3 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" Q:ER>3  D SUB W ""after"" Q" S X=1/0 W "no" Q
C4 N $ET S $ET="G T4" S X=1/0 W "no" Q
T4 S ER=$G(ER)+1 W "h",ER S $EC="" Q:ER>3  S X=1/0 W "after" Q
C5 N $ET S $ET="D T5 Q" S X=1/0 W "no" Q
T5 S ER=$G(ER)+1 W "h",ER S $EC="" Q:ER>3  S X=1/0 W "after" Q
C6 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRO:$TL&(ER>3)  Q" TS () S ^Z=1 S X=1/0 W "no" Q
C7 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRE:$TR<2  W ""a"",$TL TC  Q"
 TS ()
 S ^Z=$TR W "b",$TR
 S X=1/0
 W "no" Q
C8 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRE:$TR<2  W ""a"",$TL TC  Q"
 TS ()
 S ^Z=$TR W "b",$TR
 S:$TR<1 X=1/0
 W "yes" TC  W "c" Q
C9 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRE:$TR<2  W ""a"",$TL TC  Q"
 TS ()
 S ^Z=$TR W "b",$TR
 D:$TR<1 SUB
 W "yes" TC  W "c" Q
C10 N $ET S $ET="G T10"
 TS ()
 S ^Z=$TR W "b",$TR
 S:$TR<1 X=1/0
 W "yes" TC  W "c" Q
T10 S $EC="" W "h" TRE:$TR<2  W "a" TRO  Q
C11 N $ET S $ET="D T11 Q"
 TS ()
 S ^Z=$TR W "b",$TR
 S:$TR<1 X=1/0
 W "yes" TC  W "c" Q
T11 S $EC="" W "h" TRE:$TR<2  W "a" TRO  Q
C12 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER TRE:$TR<2  W ""a"",$TL S $EC="""" TC  Q"
 TS ()
 S ^Z=$TR W "b",$TR
 S:$TR<1 X=1/0
 W "yes" TC  W "c" Q
C13 TS ()
 D IN W "back" TC:$TL  Q
IN N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRE:$TR<2  W ""a"" Q" S ^Z=$TR W "b",$TR S:$TR<1 X=1/0 W "in" Q
C14 N $ZT S $ZT="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRE:$TR<2  W ""a"",$TL TC  Q"
 TS ()
 S ^Z=$TR W "b",$TR
 S:$TR<1 X=1/0
 W "yes" TC  W "c" Q
C15 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRE:$TR<2  W ""a"",$TL TC  Q"
 TS ()
 TS ()
 S ^Z=$TR W "b",$TL,$TR
 S:$TR<1 X=1/0
 W "yes" TC  TC  W "c" Q
C16 S X=$$F() W "f=",X Q
F() N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRE:$TR<2  W ""a"" Q 5"
 TS ()
 S ^Z=$TR W "b",$TR
 S:$TR<1 X=1/0
 W "yes" TC  Q 7
C17 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" X ""TRE:$TR<2"" W ""a"",$TL TC  Q"
 TS ()
 S ^Z=$TR W "b",$TR
 S:$TR<1 X=1/0
 W "yes" TC  W "c" Q
C18 X "N $ET S $ET=""S ER=$G(ER)+1 W """"h"""",ER S $EC="""""""" TRE:$TR<2  W """"a"""" TRO  Q"" TS ()  S ^Z=$TR W ""b"",$TR S:$TR<1 X=1/0 W ""yes"" TC" W "x" Q
C19 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRO:ER>5  Q"
 TS ()
 S ^Z=1
 S:ER="" X=1
 W "no" Q
C20 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" Q:ER>3  X ""S X=1/0"" W ""after"" Q" S X=1/0 W "no" Q
C21 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" Q:ER>3  S X=$$SUB() W ""after"" Q" S X=1/0 W "no" Q
C22 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" Q:ER>3  S $EC="",U1,"" W ""after"" Q" S X=1/0 W "no" Q
SUB() S X=1/0 Q
C23 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" Q:ER>3  TC  W ""after"" Q" S X=1/0 W "no" Q
C24 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" Q:ER>3  TRE  W ""after"" Q" S X=1/0 W "no" Q
C25 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" Q:ER>3  TRO 5 W ""after"" Q" S X=1/0 W "no" Q
C26 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRO:ER>3  Q:ER>3  TRE  W ""after"" Q" TS  S X=1/0 W "no" Q
C27 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER TRO:ER>3  Q" TS ()
 S X=1/0 W "no" Q
C28 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRO:ER>3  D SUB2 Q" TS ()
 S X=1/0 W "no" Q
SUB2 W "s" Q
C29 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRO:ER>3  Q:ER>3  TRO 7 W ""after"" Q" TS  S X=1/0 W "no" Q
C30 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRO:ER>3  Q:ER>3  S X=1/0 W ""after"" Q" TS  S X=1/0 W "no" Q
C31 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRO:ER>3  Q:ER>3  K ^G S X=^G W ""after"" Q" TS  S X=1/0 W "no" Q
C32 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRO:ER>3  Q:ER>3  Q" TS  S ^Z=1 D SUB3 W "back" TC  Q
C33 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRO:ER>3  Q:ER>3  Q 1" TS  S X=$$SUB4() W "back",$TL TC  Q
C34 N $ET S $ET="S ER=$G(ER)+1 W ""h"",ER S $EC="""" TRE:$TR<1  TRO  Q" TS () S ^Z=1 TS () S ^Z=2 D SUB3 W "back",$TL,$TR TC  Q
SUB3 TS  S X=1/0 W "no" Q
SUB4() TS  S X=1/0 W "no" Q 5
