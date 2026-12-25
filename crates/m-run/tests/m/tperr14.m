tperr14 ;
 F I=1:1:16 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
T(X) N R S R=$R_"."_$T,ER=$G(ER)+1 W X,ER,"/",$ST,"/",$TL,"/",$TR,$P($P($ZS,",",3),"-",3)," ",$P($ZS,",",2)," A",$G(A,"-"),"B",$G(B,"-"),"C",$G(C,"-")," Z",$G(^Z,"-")," ",R," " S $EC="" TRO:$TL&(ER>4)  Q
R1 TRE  Q
C1 ; xecute at the end of the line
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  D R1 W 1"
 W "n" Q
C2 ; not at the end
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  D R1 W 1" W 2
 W "n" Q
C3 ; at the end, trestart in the xecute
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  TRE  W 1"
 W "n" Q
C4 ; at the end, another error
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS  S X=1/0 W 1"
 W "n" Q
C5 ; at the end, $etrap newed in the xecute
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "N $ET S $ET=""D T(""""j"""") TRO:$TL  Q"" TS  TRE  W 1"
 W "n" Q
C6 ; at the end, restartable
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "TS ()  W ""s"",$TR TRE:$TR<2  W 1 TC"
 W "n" Q
C7 ; at the end, restartable, restart from below
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "N A S A=5 TS ()  W ""s"",$TR D:$TR<2 R1 S A=6 W 1 TC"
 W "n",$G(A) Q
C8 ; do at the end of the line, tstart in it
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 D R8
 W "n" Q
R8 TS  D R1 W 1
 Q
C9 ; do level, tstart alone
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 D R9
 W "n" Q
R9 ;
 TS
 D R1 W 1
 Q
C10 ; $ztrap, tstart at the end of its line
 N $ZT S $ZT="D T(""i"") Q:ER>2"
 W "a"
 TS
 W "b"
 D:'$D(ER) R1
 W "n" TRO  Q
C11 ; tstart at the end, trap goes on with an error
 N $ET S $ET="D T(""i"") S:ER=1 X=1/0 TRO:$TL  Q"
 W "a" TS
 ;
 D  W "x"
 . W "y"
 D R1
 Q
C12 ; tstart not at the end
 N $ET S $ET="D T(""i"") S:ER=1 X=1/0 TRO:$TL  Q"
 W "a" TS  W "b"
 D R1
 Q
C13 ; tstart as the last line of a routine's level
 N $ET S $ET="D T(""i"") S:ER=1 X=1/0 TRO:$TL  Q"
 D
 . W "a" TS
 . D R1
 Q
C14 ; function at the end of a line
 N $ET S $ET="D T(""i"") TRO:$TL  Q:$Q 6 Q"
 S X=$$R14
 W "n",X Q
R14() TS  D R1 W 1
 Q 2
C15 ; xecute at the end of the line in a do level
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 D R15 W "m"
 W "n" Q
R15 X "TS  D R1 W 1"
 W "o" Q
C16 ; the xecute has the tstart as its last command
 N $ET S $ET="D T(""i"") TRO:$TL  Q"
 X "N A S A=1 TS  S A=2 D R1"
 W "n" Q
