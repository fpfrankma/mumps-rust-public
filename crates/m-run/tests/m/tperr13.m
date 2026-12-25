tperr13 ;
 F I=16:1:30 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
T(X) N R S R=$R_"."_$T,ER=$G(ER)+1 W X,ER,"/",$ST,"/",$TL,"/",$TR,$P($P($ZS,",",3),"-",3)," ",$P($ZS,",",2)," A",$G(A,"-"),"B",$G(B,"-"),"C",$G(C,"-")," Z",$G(^Z,"-")," ",R," " S $EC="" TRO:$TL&(ER>4)  Q
C1 ; data, $test, $reference, variables without a list
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 I 1 S A=1,X=$D(^Q(1)) TS  S ^Z=1,A=2 I 0 S X=$D(^Q(2)) TS  S ^Z=2 TRE  Q
C2 ; inner level with names
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 S (A,B)=1 TS  S (A,B)=2 TS (A) S (A,B)=3 TRE  Q
C3 ; inner level with names in another frame, newed there
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 S (A,B)=1 TS  S (A,B)=2 D S3 Q
S3 N A S A=5 TS (A,B) S (A,B)=6 TRE  Q
C4 ; new in the level of the tstart
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 S A=1 TS  N A S A=2 TRE  Q
C5 ; new before the tstart
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 S A=1 N A S A=2 TS  S A=3 TRE  Q
C6 ; $etrap newed after the tstart
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 TS  N $ET S $ET="D T(""j"") TRO:$TL  Q" TRE  Q
C7 ; $etrap set after the tstart
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 TS  S $ET="D T(""j"") TRO:$TL  Q" TRE  Q
C8 ; locks
 N $ET S $ET="D T(""i"") ZSH ""L"":L W $O(L(""L"",""""),-1) TRO:$TL  Q"
 TS  L +^Q(1):0 TS  L +^Q(2):0 TRE  Q
C9 ; xecute: tstart and trestart in it
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "N A S A=5 TS  S A=6 TRE  W 1" W "n" Q
C10 ; xecute with its own trap
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "N $ET S $ET=""D T(""""j"""") TRO:$TL  Q"" TS  S A=6 TRE  W 1" W "n" Q
C11 ; restart that works, in an xecute
 S K=0 X "S K=K+1 N A S A=K TS ()  W K,$ST TRE:$TR<2  TC  W ""e""" W "n" Q
C12 ; restart that works, xecute in xecute, from below
 S K=0 X "S K=K+1 X ""S K=K+1 TS ()  W K,$ST D S12 TC  W """"e"""""" W ""f""" W "n" Q
S12 TRE:$TR<2  Q
C13 ; error after a restart in an xecute: which level
 S K=0,$ET="D T(""i"") TRO:$TL  Q" X "S K=K+1 N A S A=K TS ()  W K,$ST TRE:$TR<2  S X=1/0" W "n" Q
C14 ; transaction from the program around, trestnot in an xecute
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 TS  S A=4 X "N A S A=5 TRE" W "n" Q
C15 ; two xecutes
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "S A=5 X ""TS  TRE"" W 2" W "n" Q
C16 ; xecute in a function
 S X=$$S16 W "f",X Q
S16() N $ET S $ET="D T(""i"") TRO:$TL  Q:$Q 6 Q"
 X "TS  TRE" Q 1
C17 ; tstart in an xecute, trestart below in a do level
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  D S17 W 1" W "n" Q
S17 TRE  Q
C18 ; no trap of its own: the count of levels
 TS  S ^Z=1 TS  S ^Z=2 D S17 Q
C19 ; a for loop
 N $ET S $ET="D T(""i"") G T19" F J=1:1:3 TS:$TL<1  W "l",J TRE:J=2
 Q
T19 W "g",J TRO:$TL  Q
C20 ; an error that is not trestnot leaves the levels
 N $ET S $ET="D T(""i"") TRO:$TL  Q" S X="TS  S X=1/0 W 1"
 X X W "n" Q
C21 ; xecute, below it a do level, newed variables
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 S A=1 X "N A S A=2 TS  D S17 W 1" W "n" Q
C22 ; the same with a block between
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  D S22 W 1" W "n" Q
S22 D  Q
 . TRE
C23 ; xecute below xecute
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "S A=2 TS  X ""TRE"" W 1" W "n" Q
C24 ; xecute with its own trap, trestart below
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "N $ET S $ET=""D T(""""j"""") TRO:$TL  Q"" TS  D S17 W 1" W "n" Q
C25 ; tstart in the program, xecute, trestart below
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 TS  X "D S17 W 1" W "n" Q
C26 ; tstart in an xecute of a function
 S X=$$S26 W "f",X Q
S26() N $ET S $ET="D T(""i"") TRO:$TL  Q:$Q 6 Q"
 X "TS  D S17 W 1" Q 3
C27 ; two xecutes around the tstart
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "S A=5 X ""TS  D S17 W 1"" W 2" W "n" Q
C28 ; a trap that restarts normally, tstart in an xecute, error below, trap further out
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS ()  W ""s"",$TR D:$TR<1 S28 W 1 TC" W "n" Q
S28 N $ET S $ET="S $EC="""" TRE" S X=1/0 Q
C29 ; restart from a level below into an xecute
 X "S K=$G(K)+1 TS ()  W K,$TR D:$TR<2 S17 W 1 TC" W "n" K K Q
C30 ; the place after a failed restart, then another error in the trap
 N $ET S $ET="D T(""i"") S:ER=1 X=1/0 TRO:$TL  Q"
 S X=1 TS
 S X=2
 D S17
 Q
