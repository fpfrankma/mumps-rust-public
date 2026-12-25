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
 D A34
 D A35
 D A36
 D A37
 Q
A0 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "0> ",!
 O "s.txt":(NEWVERSION:STREAM) U "s.txt" W "abc" D Z W # D Z W "x",#,"def" D Z C "s.txt" D DUMP("s.txt")
 U 0 Q
A1 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "1> ",!
 O "s.txt":(NEWVERSION:STREAM:NOWRAP) U "s.txt" W "a",!,"abc" C "s.txt" D DUMP("s.txt")
 U 0 Q
A2 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "2> ",!
 O "s.txt":(NEWVERSION:STREAM:RECORDSIZE=5) U "s.txt" W "abcdefghijkl" D Z C "s.txt" D DUMP("s.txt")
 U 0 Q
A3 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "3> ",!
 O "s.txt":(READONLY:STREAM) U "s.txt" F  R X D Z Q:$ZEOF
 C "s.txt"
 U 0 Q
A4 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "4> ",!
 O "s.txt":(READONLY:STREAM:RECORDSIZE=5) U "s.txt" F  R X D Z Q:$ZEOF
 C "s.txt"
 U 0 Q
A5 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "5> ",!
 O "s.txt":(NEWVERSION:WIDTH=5) U "s.txt" W "abcdefghijkl" D Z W ! U "s.txt":WIDTH=8 W "abcdefghijkl" U "s.txt":NOWRAP W "xabcdefghijkl" C "s.txt" D DUMP("s.txt")
 U 0 Q
A6 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "6> ",!
 O "s.txt":(NEWVERSION:NOWRAP) U "s.txt":WIDTH=5 W "abcdefghijkl" D Z U "s.txt":WIDTH=0 W ! D Z W "abcdefghijkl" D Z C "s.txt" D DUMP("s.txt")
 U 0 Q
A7 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "7> ",!
 O "s.txt":(NEWVERSION:LENGTH=3) U "s.txt" W !! D Z W ! D Z W ! D Z U "s.txt":LENGTH=0 W !!!!! D Z C "s.txt"
 U 0 Q
A8 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "8> ",!
 O "s.txt":(NEWVERSION) U "s.txt" F I=1:1:70 W !
 D Z C "s.txt"
 U 0 Q
A9 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "9> ",!
 O "s.txt":(NEWVERSION:RECORDSIZE=40000) U "s.txt" W $J("",39999) D Z C "s.txt"
 U 0 Q
A10 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "10> ",!
 O "s.txt":(NEWVERSION:RECORDSIZE=2000000) U "s.txt" W "a" D Z C "s.txt"
 U 0 Q
A11 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "11> ",!
 O "s.txt":(NEWVERSION:RECORDSIZE=0) U "s.txt" W "a" D Z C "s.txt"
 U 0 Q
A12 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "12> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F:READONLY U F R X D Z U F:REWIND D Z R X D Z U F:SEEK="6" R X D Z U F:SEEK="+2" R X D Z U F:SEEK="-3" R X D Z U F:SEEK="100" D Z R X D Z C F
 U 0 Q
A13 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "13> ",!
 S F="c.txt"
 O F:(READONLY:SEEK="7") U F R X D Z C F:NODESTROY O F U F D Z R X D Z C F O F U F R X D Z C F
 U 0 Q
A14 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "14> ",!
 S F="c.txt"
 O F:APPEND U F W "app",! D Z U F:REWIND R X D Z C F
 U 0 Q
A15 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "15> ",!
 S F="c.txt"
 O F U F R X U F:TRUNCATE D Z W "tr",! C F D DUMP(F)
 U 0 Q
A16 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "16> ",!
 S F="c.txt"
 O F U F R X R X R X D Z W "end",! D Z R X D Z C F D DUMP(F)
 U 0 Q
A17 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "17> ",!
 S F="c.txt"
 O F U F F  R X Q:$ZEOF
 D Z W "end",! D Z U F:REWIND D Z R X D Z C F D DUMP(F)
 U 0 Q
A18 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "18> ",!
 S F="c.txt"
 O F:READONLY U F F  R X Q:$ZEOF
 D Z U F:REWIND D Z R X D Z C F
 U 0 Q
A19 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "19> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F C F:DELETE U 0 W $ZSEARCH("c.txt"),"|",$I,!
 U 0 Q
A20 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "20> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F C F:RENAME="d.txt" U 0 W $ZSEARCH("c.txt"),"|",$ZSEARCH("d.txt"),"|",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F C F:RENAME="d.txt"
 U 0 Q
A21 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "21> ",!
 S F="c.txt"
 O F C F:(RENAME="d.txt":REPLACE) D DUMP("d.txt")
 U 0 Q
A22 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "22> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F:DELETE
 U 0 Q
A23 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "23> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F:DELETE U F R X D Z W "a" D Z C F
 U 0 Q
A24 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "24> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F:READONLY O F:NEWVERSION U F R X D Z C F
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F:READONLY U F R X O F:REWIND U F D Z R X D Z O F U F R X D Z C F
 U 0 Q
A25 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "25> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F:READONLY O F:APPEND U F W "xx" C F D DUMP(F)
 U 0 Q
A26 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "26> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F O "e.txt":NEWVERSION U F R X U "e.txt" W "abc" U F D Z U "e.txt" D Z W "d",! U F R X D Z C F W $I,! C "e.txt" W $I,! D DUMP("e.txt")
 U 0 Q
A27 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "27> ",!
 O "/dev/null" U "/dev/null" W "abc",!,"d" D Z R X D Z R X D Z
 C "/dev/null"
 U 0 Q
A28 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "28> ",!
 O "/dev/null" U "/dev/null" R *X D Z C "/dev/null"
 U 0 Q
A29 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "29> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F R X:0 D Z R *X:0 D Z R X#3:5 D Z F I=1:1:4 R X:0 D Z
 C F
 U 0 Q
A30 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "30> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F W /EOF D Z C F D DUMP(F)
 U 0 Q
A31 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "31> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F S $X=5 D Z W ?8,"a",! S $Y=7 D Z C F D DUMP(F)
 U 0 Q
A32 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "32> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F O "e.txt" O "/dev/null" U F R X U 0 ZSHOW "D" C F,"e.txt" U 0 ZSHOW "D" O F:(STREAM:NOWRAP:READONLY) O "e.txt":(FIXED:RECORDSIZE=10:EXCEPTION="Q") ZSHOW "D"  C F,"e.txt"
 U 0 Q
A33 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "33> ",!
 S F="c.txt"
 O F:(CHSET="M") U F R X D Z C F O F:(CHSET="UTF-8") U F R X D Z C F
 U 0 Q
A34 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "34> ",!
 S F="c.txt"
 O F:(CHSET="ISO-8859-1") U F R X D Z C F
 U 0 Q
A35 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "35> ",!
 S F="c.txt"
 O F:ICHSET="FOO" U F R X D Z C F
 U 0 Q
A36 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "36> ",!
 S F="c.txt"
 O F:NEWVERSION U F W "a",$C(13,10),"b",$C(13,10) C F O F U F R X D Z R X D Z R X D Z C F
 U 0 Q
A37 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "37> ",!
 S F="c.txt"
 O F:NEWVERSION U F W "v1",! C F O F:NEWVERSION U F W "v2",! C F D DUMP(F) S A=$ZSEARCH("c.txt*") U 0 W A,! F  S A=$ZSEARCH("c.txt*") Q:A=""  W A,!
 U 0 Q
ER S EE=$ZS,EI=$I,EC=$EC,EZ=$ZEOF,ED=$DEVICE,EA=$ZA U 0 C:EI]1 EI W "  ERR ",EE," I=",EI," EC=",EC," eof",EZ," a",EA," d",ED,! S $EC="" Q
DUMP(F) N S,X,OI S S="",OI=$I O F:(READONLY:FIXED:RECORDSIZE=1:NOWRAP) U F F  R X#1 Q:$ZEOF  S S=S_X
 C F U OI W "  file ",F,"=",$S($L(S)>200:$L(S)_":"_$ZWRITE($E(S,1,60))_".."_$ZWRITE($E(S,$L(S)-60,$L(S))),1:$ZWRITE(S)),! Q
Z N ZX,ZY,ZK,ZB,ZA,ZE,ZD,ZI,ZT S ZX=$X,ZY=$Y,ZK=$KEY,ZB=$ZB,ZA=$ZA,ZE=$ZEOF,ZD=$DEVICE,ZI=$I,ZT=$T U 0
 W "  X=",$S($L($G(X))>200:$L(X)_":"_$ZWRITE($E(X,1,30)),1:$ZWRITE($G(X,"undef")))," x",ZX," y",ZY," t",ZT," k",$ZWRITE(ZK)," b",$ZWRITE(ZB)," a",ZA," e",ZE," d",$ZWRITE(ZD)," i",$ZWRITE(ZI),! K X U ZI Q
