tperr10 ;
 F I=1:1:16 W !,I,": " D ONE
 Q
ONE N $ET S $ET="D ERR Q" K ^Z,^Y,ER,A,B,C S $EC="",(A,B,C)=0
 D @("C"_I) S RR=$R_$T W " | ",$ST," ",$TL,$TR,$S($EC="":"",1:"ec")," A",$G(A,"-")," B",$G(B,"-"),$S($D(^Z):" Z="_^Z,1:"")," ",RR S $EC="" TRO:$TL  Q
ERR W " ERR ",$ST," ",$P($ZS,",",1,3)," / ",$P($P($ZS,",",5,9)," "),$P($P($ZS,",",5),"E-",2)," ",$TL,$TR," EC=",$EC,$S($D(^Z):" Z="_^Z,1:"") S $EC="" TRO:$TL  Q
T(X) S $EC="",ER=$G(ER)+1 W X,ER,"/",$ST,"/",$TL,"/",$TR," " Q
C1 ; implicit end into a trap
 N $ET S $ET="D T(""o"") D A1 W ""after"" Q" S X=1/0 Q
A1 N $ET S $ET="D T(""i"")" S X=1/0 Q
C2 ; into a trap, function
 N $ET S $ET="D T(""o"") S X=$$A2 W ""after"",X Q" S X=1/0 Q
A2() N $ET S $ET="D T(""i"")" S X=1/0 Q 1
C3 ; explicit quit
 N $ET S $ET="D T(""o"") D A3 W ""after"" Q" S X=1/0 Q
A3 N $ET S $ET="D T(""i"") Q" S X=1/0 Q
C4 ; quit skipped, then the end
 N $ET S $ET="D T(""o"") D A4 W ""after"" Q" S X=1/0 Q
A4 N $ET S $ET="D T(""i"") Q:0" S X=1/0 Q
C5 ; into a trap of $ztrap
 N $ZT S $ZT="D T(""o"") Q:ER>4  D A1 W ""after"" Q" S X=1/0 Q
C6 ; a $ztrap that ends with a quit, called by a trap
 N $ET S $ET="D T(""o"") D A6 W ""after"" Q" S X=1/0 Q
A6 N $ZT S $ZT="D T(""i"") Q" S X=1/0 Q
C7 ; the trap of an xecute called by a trap
 N $ET S $ET="D T(""o"") X ""N $ET S $ET=""""D T(""""""""i"""""""")"""" S X=1/0"" W ""after"" Q" S X=1/0 Q
C8 ; three levels, all ending by themselves
 N $ET S $ET="D T(""o"") D A8 W ""after"" Q" S X=1/0 Q
A8 N $ET S $ET="D T(""i"") D B8 W ""then"" Q" S X=1/0 Q
B8 N $ET S $ET="D T(""j"")" S X=1/0 Q
C9 ; $ecode kept
 N $ET S $ET="D T(""o"") D A9 W ""after"" Q" S X=1/0 Q
A9 N $ET S $ET="W ""i"" S:ER>4 $EC=""""" S X=1/0 Q
C10 ; in a for loop
 N $ET S $ET="D T(""o"") F J=1:1:3 D A1 W ""after""" S X=1/0 Q
C11 ; argument list: do with two labels
 N $ET S $ET="D T(""o"") D A1,A1 W ""after"" Q" S X=1/0 Q
C12 ; function in the middle of a trap's expression, function outside
 S X=$$F12 W "f",X Q
F12() N $ET S $ET="D T(""o"") S X=1+$$A2()_2 W ""after"",X Q 9" S X=1/0 Q 1
C13 ; trap left by goto: no trap any more
 N $ET S $ET="G T13" S X=1/0 Q
T13 S $EC="" D A1 W "after" Q
C14 ; implicit end after an own transaction was committed
 N $ET S $ET="D T(""o"") D A14 W ""after"" Q" S X=1/0 Q
A14 N $ET S $ET="D T(""i"") TC" TS () S X=1/0 Q
C15 ; empty text of the trap but a comment
 N $ET S $ET="D T(""o"") D A15 W ""after"" Q" S X=1/0 Q
A15 N $ET S $ET=" S $EC=""""" S X=1/0 Q
C16 ; block in the trapped level
 N $ET S $ET="D T(""o"") D A16 W ""after"" Q" S X=1/0 Q
A16 ;
 D  W "c" Q
 . N $ET S $ET="D T(""i"")" S X=1/0
