A ;
 S $ZT=""
 D A0
 D A1
 D A2
 D A3
 D A4
 D A5
 D A6
 D A7
 D A8
 D A9
 D A10
 D A11
 D A12
 D A13
 D A14
 D A15
 D A16
 D A17
 D A18
 D A19
 D A20
 D A21
 D A22
 D A23
 D A24
 D A25
 D A26
 D A27
 D A28
 D A29
 D A30
 D A31
 D A32
 D A33
 Q
A0 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "0> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F O "e.txt":NEWVERSION U F R X U "e.txt" W "abc" U F D Z U "e.txt" D Z W "d",! U F R X D Z C F W $I,! C "e.txt" W $I,! D DUMP("e.txt")
 U 0 Q
A1 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "1> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F R X:0 D Z R *X:0 D Z R X#3:5 D Z F I=1:1:4 R X:0 D Z
 C F
 U 0 Q
A2 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "2> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F F I=1:1:12 R X#3 D Z Q:$ZEOF
 C F
 U 0 Q
A3 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "3> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F F I=1:1:20 R *X D Z Q:$ZEOF
 C F
 U 0 Q
A4 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "4> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F W /EOF D Z C F D DUMP(F)
 U 0 Q
A5 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "5> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F S $X=5 D Z W ?8,"a",! S $Y=7 D Z C F D DUMP(F)
 U 0 Q
A6 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "6> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F O "e.txt" O "/dev/null" U F R X U 0 ZSHOW "D" C F,"e.txt" U 0 ZSHOW "D" O F:(STREAM:NOWRAP:READONLY) O "e.txt":(FIXED:RECORDSIZE=10:EXCEPTION="Q") ZSHOW "D"  C F,"e.txt" ZSHOW "D"
 U 0 Q
A7 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "7> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F S X=$X C F U F
 U 0 Q
A8 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "8> ",!
 S F="c.txt"
 O F::"FOO" U 0 W "ok"
 U 0 Q
A9 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "9> ",!
 S F="c.txt"
 O F:(NEWVERSION:READONLY) U F W 1
 U 0 Q
A10 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "10> ",!
 S F="c.txt"
 O F:FOLLOW U F R X D Z R X D Z R X D Z R X:1 D Z C F
 U 0 Q
A11 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "11> ",!
 S F="c.txt"
 O F:(READONLY:EXCEPTION="W ""EX"" S $EC="""" ZG "_($ZL-1))
 U 0 Q
A12 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "12> ",!
 O "zz1":(READONLY:EXCEPTION="W ""EX"",$ZS,! ZG "_($ZL-1))
 U 0 Q
A13 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "13> ",!
 S F="c.txt"
 O F:(EXCEPTION="W ""EX""") U F:EXCEPTION="" F  R X Q:$ZEOF
 D Z C F
 U 0 Q
A14 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "14> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F:READONLY U F R X U 0 S X=$ZSEARCH("*.txt") W X,! F  S X=$ZSEARCH("*.txt") Q:X=""  W X,!
 C F
 U 0 Q
A15 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "15> ",!
 S X=$ZSEARCH("c.txt",1),Y=$ZSEARCH("*.txt",2),Z=$ZSEARCH("c.txt",1),W=$ZSEARCH("*.txt",2) W X,",",Y,",",Z,",",W,!
 W $ZSEARCH("*.txt",-1),",",$ZSEARCH("*.txt",-1),!
 W $ZSEARCH("*.txt",256),!
 U 0 Q
A16 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "16> ",!
 W $ZPARSE("a.b","","","","SYNTAX_ONLY"),"|",$ZPARSE("/nosuch/a.b","","","","SYNTAX_ONLY"),"|",$ZPARSE("/nosuch/a.b","","","","NO_CONCEAL"),"|",$ZPARSE("a.b","","","","NO_CONCEAL"),!
 U 0 Q
A17 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "17> ",!
 W $ZPARSE("a.b","FOO")
 U 0 Q
A18 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "18> ",!
 W $ZPARSE("a.b","DIR"),$ZPARSE("a.b","directory")
 U 0 Q
A19 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "19> ",!
 W $ZPARSE("a.b","","","","FOO")
 U 0 Q
A20 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "20> ",!
 O "x y.txt":NEWVERSION U "x y.txt" W 1 C "x y.txt" W $ZSEARCH("x y.txt"),!
 U 0 Q
A21 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "21> ",!
 S F="c.txt"
 O F:(NEWVERSION:FIXED:RECORDSIZE=5) U F W "ab" S $X=0 W "cd" D Z C F D DUMP(F)
 U 0 Q
A22 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "22> ",!
 S F="c.txt"
 O F:(NEWVERSION:FIXED:RECORDSIZE=5) U F W "ab",*65,*66,*67,*68 D Z W *10 D Z C F D DUMP(F)
 U 0 Q
A23 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "23> ",!
 S F="c.txt"
 O F:(NEWVERSION:FIXED:RECORDSIZE=5) U F W # D Z W "a",# D Z W !,! D Z C F D DUMP(F)
 U 0 Q
A24 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "24> ",!
 S F="c.txt"
 O F:(NEWVERSION:RECORDSIZE=5:NOWRAP) U F W "abcde",*65,*66 D Z W *10 D Z W "xyz" C F D DUMP(F)
 U 0 Q
A25 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "25> ",!
 S F="c.txt"
 O F:(NEWVERSION:RECORDSIZE=5) U F W "abcde",*65,*66 D Z W ?17,"x" D Z W ! D Z W "abcde" D Z W ! D Z C F D DUMP(F)
 U 0 Q
A26 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "26> ",!
 S F="c.txt"
 O F:(NEWVERSION:RECORDSIZE=5) U F W "abcde" C F D DUMP(F)
 U 0 Q
A27 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "27> ",!
 S F="c.txt"
 O F:(NEWVERSION:NOWRAP) U F W "ab",?70000,"x" D Z C F D DUMP(F)
 U 0 Q
A28 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "28> ",!
 S F="c.txt"
 O F:(NEWVERSION:STREAM:NOWRAP) U F F I=1:1:10 W $J("",10000)
 D Z W ! D Z C F D DUMP(F)
 U 0 Q
A29 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "29> ",!
 S F="c.txt"
 O F:(READONLY:STREAM:NOWRAP) U F R X D Z R X D Z C F
 U 0 Q
A30 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "30> ",!
 S F="c.txt"
 O F:(READONLY:FIXED:NOWRAP:RECORDSIZE=512) U F R X D Z R X#1024 D Z R X D Z C F
 U 0 Q
A31 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "31> ",!
 S F="c.txt"
 O F:(NEWVERSION:FIXED:NOWRAP:RECORDSIZE=512) U F W $J("",1000) D Z W "ab" D Z C F D DUMP(F)
 U 0 Q
A32 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "32> ",!
 S F="c.txt"
 O F:(NEWVERSION:FIXED:RECORDSIZE=5) U F W "abcde" D Z C F D DUMP(F)
 U 0 Q
A33 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "33> ",!
 S F="c.txt"
 O F:(NEWVERSION:FIXED:RECORDSIZE=5) U F W "abcde",! D Z C F D DUMP(F)
 U 0 Q
ER S EE=$ZS,EI=$I,EC=$EC,EZ=$ZEOF,ED=$DEVICE,EA=$ZA U 0 C:EI]1 EI W "  ERR ",EE," I=",EI," EC=",EC," eof",EZ," a",EA," d",ED,! S $EC="" Q
DUMP(F) N S,X,OI S S="",OI=$I O F:(READONLY:FIXED:RECORDSIZE=1:NOWRAP) U F F  R X#1 Q:$ZEOF  S S=S_X
 C F U OI W "  file ",F,"=",$S($L(S)>200:$L(S)_":"_$ZWRITE($E(S,1,60))_".."_$ZWRITE($E(S,$L(S)-60,$L(S))),1:$ZWRITE(S)),! Q
Z N ZX,ZY,ZK,ZB,ZA,ZE,ZD,ZI,ZT S ZX=$X,ZY=$Y,ZK=$KEY,ZB=$ZB,ZA=$ZA,ZE=$ZEOF,ZD=$DEVICE,ZI=$I,ZT=$T U 0
 W "  X=",$S($L($G(X))>200:$L(X)_":"_$ZWRITE($E(X,1,30)),1:$ZWRITE($G(X,"undef")))," x",ZX," y",ZY," t",ZT," k",$ZWRITE(ZK)," b",$ZWRITE(ZB)," a",ZA," e",ZE," d",$ZWRITE(ZD)," i",$ZWRITE(ZI),! K X U ZI Q
