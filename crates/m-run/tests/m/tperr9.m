tperr9 ;
 F I=1:1:20 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
T(X) S $EC="",ER=$G(ER)+1 W X,ER,"/",$ST,"/",$TL,"/",$TR," " Q
IT TS () W "s",$TR S X=1/0 W "no" Q
IF() TS () W "s",$TR S X=1/0 W "no" Q 7
C1 ; trap -> level -> level that ends by restart
 N $ET S $ET="D T(""o"") D M1 W ""after"",$ST,$TL,$TR Q" S X=1/0 Q
M1 W "m" N $ET S $ET="D T(""i"") TRE" D IT W "m2" Q
C2 ; trap -> level that ends by restart
 N $ET S $ET="D T(""o"") D M2 W ""after"",$ST,$TL,$TR Q" S X=1/0 Q
M2 N $ET S $ET="D T(""i"") TRE" TS () W "s",$TR S X=1/0 W "no" Q
C3 ; the same, the trap called it with a function
 N $ET S $ET="D T(""o"") S X=$$M3 W ""after"",X,$ST,$TL,$TR Q" S X=1/0 Q
M3() N $ET S $ET="D T(""i"") TRE" TS () W "s",$TR S X=1/0 W "no" Q 4
C4 ; the same, from xecute in the trap
 N $ET S $ET="D T(""o"") X ""D M2 W 1"" W ""after"",$ST,$TL,$TR Q" S X=1/0 Q
C5 ; an outer trap further away, normal levels between
 N $ET S $ET="D T(""o"") D A5 W ""after"" Q" S X=1/0 Q
A5 D M2 W "a" D M2 W "b" Q
C6 ; $ztrap outside
 N $ZT S $ZT="D T(""o"") Q:ER>4  D M2 W ""after"",$ST,$TL,$TR Q" S X=1/0 Q
C7 ; function level with the trap at work
 S X=$$F7 W "f",X Q
F7() N $ET S $ET="D T(""o"") D M2 W ""after"",$ST,$TL,$TR Q 5" S X=1/0 Q 1
C8 ; two traps at work, both called on
 N $ET S $ET="D T(""o"") D B8 W ""after"",$ST,$TL,$TR Q" S X=1/0 Q
B8 N $ET S $ET="D T(""p"") D M2 W ""then"",$ST,$TL,$TR Q" S X=1/0 Q
C9 ; the same, level between
 N $ET S $ET="D T(""o"") D B9 W ""after"",$ST,$TL,$TR Q" S X=1/0 Q
B9 D B8 W "b9" Q
C10 ; trap left by goto, then the call
 N $ET S $ET="G T10" S X=1/0 Q
T10 S $EC="" D M2 W "t",$ST Q
C11 ; transaction open further out: only that one can restart
 N $ET S $ET="D T(""o"") TS ()  W ""u"",$TR D:$TR<1 A11 W ""after"" TRO  Q" S X=1/0 Q
A11 N $ET S $ET="D T(""i"") TRE" S X=1/0 Q
C12 ; the trap that ends had an open transaction before it
 N $ET S $ET="D T(""o"") TRO  D M2 W ""after"",$ST,$TL,$TR Q" TS () S X=1/0 Q
C13 ; zgoto instead
 N $ET S $ET="D T(""o"") D A13 W ""after"" Q" S X=1/0 Q
A13 TS () S X=$TR W "a",X ZGOTO:X<1 $ST+1:T13 W "x" TRE  Q
T13 W "t",$TL TRO:$TL  TS () W "v",$TR TRE:$TR<1  TC  Q
C14 ; trestart without a trap in a level called by a trap: goes on
 N $ET S $ET="D T(""o"") D A14 W ""after"" Q" S X=1/0 Q
A14 TS () W "a",$TR TRE:$TR<2  TC  Q
C15 ; trap in an inner level restarts a transaction of a level called by the trap
 N $ET S $ET="D T(""o"") D A15 W ""after"" Q" S X=1/0 Q
A15 TS () W "a",$TR D:$TR<2 A11 W "b" TC  Q
C16 ; the level of the tstart is in its trap, called by a trap, error passed on
 N $ET S $ET="D T(""o"") D A16 W ""after"" Q" S X=1/0 Q
A16 N $ET S $ET="D T(""i"") TRE" TS () W "a",$TR D B16 W "b" TC  Q
B16 N $ET S $ET="W ""j"" Q" S X=1/0 Q
C17 ; quit instead of the silent end, for comparison
 N $ET S $ET="D T(""o"") D A17 W ""after"" Q" S X=1/0 Q
A17 N $ET S $ET="D T(""i"") TRO  Q" TS () S X=1/0 Q
C18 ; implicit end of the trap that rolls back
 N $ET S $ET="D T(""o"") D A18 W ""after"" Q" S X=1/0 Q
A18 N $ET S $ET="D T(""i"")" TS () S X=1/0 Q
C19 ; in a for loop of the trap
 N $ET S $ET="D T(""o"") F J=1:1:2 D M2 W ""after"",J" S X=1/0 Q
C20 ; block in the trap's level: the caller is a block
 N $ET S $ET="D T(""o"") D A20 W ""after"" Q" S X=1/0 Q
A20 ;
 D  W "c" Q
 . N $ET S $ET="D T(""i"") TRE" TS () W "s",$TR S X=1/0
