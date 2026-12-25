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
 O "none.txt":READONLY
 U 0 Q
A1 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "1> ",!
 O "none.txt":READONLY:0 W "T",$T,!
 U 0 Q
A2 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "2> ",!
 O "/no/such/dir.txt":NEWVERSION
 U 0 Q
A3 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "3> ",!
 O "/no/such/dir.txt":NEWVERSION:0 W "T",$T,!
 U 0 Q
A4 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "4> ",!
 O "a.txt":NEWVERSION U "a.txt" D Z W "line1",! D Z W "line2",!!,"l4" D Z
 C "a.txt" D DUMP("a.txt")
 U 0 Q
A5 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "5> ",!
 O "a.txt":READONLY U "a.txt" F I=1:1:7 R X D Z
 C "a.txt"
 U 0 Q
A6 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "6> ",!
 O "a.txt":READONLY U "a.txt" F I=1:1:12 R X#3 D Z Q:$ZEOF
 C "a.txt"
 U 0 Q
A7 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "7> ",!
 O "a.txt":READONLY U "a.txt" F I=1:1:20 R *X D Z Q:$ZEOF
 R *X D Z
 C "a.txt"
 U 0 Q
A8 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "8> ",!
 O "a.txt":(READONLY:EXCEPTION="S QQ=$ZS,QI=$I U 0 W ""EXC "",QQ,"" "",QI,! ZG "_$ZL_":XX") U "a.txt" F I=1:1:7 R X D Z
XX U 0 W "xx",!
 C "a.txt"
 U 0 Q
A9 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "9> ",!
 O "a.txt" U "a.txt" D Z R X D Z W "NEW",! D Z R X D Z
 C "a.txt" D DUMP("a.txt")
 U 0 Q
A10 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "10> ",!
 O "a.txt":APPEND U "a.txt" D Z W "app",! D Z
 C "a.txt" D DUMP("a.txt")
 U 0 Q
A11 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "11> ",!
 O "a.txt":TRUNCATE U "a.txt" D Z
 C "a.txt" D DUMP("a.txt")
 U 0 Q
A12 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "12> ",!
 O "b.txt":NEWVERSION U "b.txt" W "abc" C "b.txt" D DUMP("b.txt")
 U 0 Q
A13 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "13> ",!
 O "b.txt":NEWVERSION U "b.txt" W "abc",#,"def",?10,"x",*65,*10,*7,"q",! D Z C "b.txt" D DUMP("b.txt")
 U 0 Q
A14 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "14> ",!
 O "b.txt":NEWVERSION U "b.txt" W # D Z W !,# D Z C "b.txt" D DUMP("b.txt")
 U 0 Q
A15 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "15> ",!
 O "b.txt":NEWVERSION U "b.txt" W "a"_$C(10)_"b"_$C(13)_"c"_$C(9)_"d" D Z W $C(8) D Z  C "b.txt" D DUMP("b.txt")
 U 0 Q
A16 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "16> ",!
 O "b.txt":(READONLY) U "b.txt" F  R X D Z Q:$ZEOF
 C "b.txt"
 U 0 Q
A17 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "17> ",!
 O "b.txt":(READONLY) U "b.txt" W "x"
 C "b.txt"
 U 0 Q
A18 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "18> ",!
 C "b.txt"
 U 0 Q
A19 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "19> ",!
 O "b.txt":(NEWVERSION:RECORDSIZE=10) U "b.txt" W "abcdefghijklmnopqrstuvwxyz" D Z W ! D Z C "b.txt" D DUMP("b.txt")
 U 0 Q
A20 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "20> ",!
 O "b.txt":(READONLY:RECORDSIZE=10) U "b.txt" F  R X D Z Q:$ZEOF
 C "b.txt"
 U 0 Q
A21 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "21> ",!
 O "b.txt":(NEWVERSION:RECORDSIZE=10:NOWRAP) U "b.txt" W "abcdefghijklmnopqrstuvwxyz" D Z W ! D Z W "xy" C "b.txt" D DUMP("b.txt")
 U 0 Q
A22 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "22> ",!
 O "b.txt":(NEWVERSION:STREAM:NOWRAP:RECORDSIZE=10) U "b.txt" W "abcdefghijklmnopqrstuvwxyz" D Z W ! D Z C "b.txt" D DUMP("b.txt")
 U 0 Q
A23 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "23> ",!
 O "b.txt":(READONLY:RECORDSIZE=10:STREAM:NOWRAP) U "b.txt" F  R X D Z Q:$ZEOF
 C "b.txt"
 U 0 Q
A24 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "24> ",!
 O "b.txt":(READONLY:RECORDSIZE=10:NOWRAP) U "b.txt" F  R X D Z Q:$ZEOF
 C "b.txt"
 U 0 Q
A25 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "25> ",!
 O "b.txt":(NEWVERSION:FIXED:RECORDSIZE=10) U "b.txt" W "abc" D Z W ! D Z W "abcdefghijklmnop" D Z W ! D Z W "q" D Z C "b.txt" D DUMP("b.txt")
 U 0 Q
A26 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "26> ",!
 O "b.txt":(READONLY:FIXED:RECORDSIZE=10) U "b.txt" F  R X D Z Q:$ZEOF
 C "b.txt"
 U 0 Q
A27 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "27> ",!
 O "b.txt":(READONLY:FIXED:RECORDSIZE=7) U "b.txt" F  R X D Z Q:$ZEOF
 C "b.txt"
 U 0 Q
A28 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "28> ",!
 O "b.txt":(READONLY:FIXED:RECORDSIZE=10) U "b.txt" F  R X#4 D Z Q:$ZEOF
 C "b.txt"
 U 0 Q
A29 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "29> ",!
 O "b.txt":(NEWVERSION:FIXED:RECORDSIZE=10:NOWRAP) U "b.txt" W "abcdefghijklmnop" D Z W ! D Z W #,"z",?20,"y" D Z C "b.txt" D DUMP("b.txt")
 U 0 Q
A30 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "30> ",!
 O "b.txt":(NEWVERSION:VARIABLE:RECORDSIZE=10) U "b.txt" W "abcdefghijklmnop" D Z W ! D Z W "q" D Z C "b.txt" D DUMP("b.txt")
 U 0 Q
A31 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "31> ",!
 O "b.txt":(NEWVERSION:VARIABLE:NOWRAP:RECORDSIZE=10) U "b.txt" W "abcdefghijklmnop" D Z W ! D Z W "q" D Z C "b.txt" D DUMP("b.txt")
 U 0 Q
A32 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "32> ",!
 O "b.txt":NEWVERSION U "b.txt" F I=1:1:4 W $J("",10000)
 D Z W ! D Z C "b.txt" D DUMP("b.txt")
 U 0 Q
A33 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "33> ",!
 O "b.txt":READONLY U "b.txt" F  R X D Z Q:$ZEOF
 C "b.txt"
 U 0 Q
ER S EE=$ZS,EI=$I,EC=$EC,EZ=$ZEOF,ED=$DEVICE,EA=$ZA U 0 C:EI]1 EI W "  ERR ",EE," I=",EI," EC=",EC," eof",EZ," a",EA," d",ED,! S $EC="" Q
DUMP(F) N S,X,OI S S="",OI=$I O F:(READONLY:FIXED:RECORDSIZE=1:NOWRAP) U F F  R X#1 Q:$ZEOF  S S=S_X
 C F U OI W "  file ",F,"=",$S($L(S)>200:$L(S)_":"_$ZWRITE($E(S,1,60))_".."_$ZWRITE($E(S,$L(S)-60,$L(S))),1:$ZWRITE(S)),! Q
Z N ZX,ZY,ZK,ZB,ZA,ZE,ZD,ZI,ZT S ZX=$X,ZY=$Y,ZK=$KEY,ZB=$ZB,ZA=$ZA,ZE=$ZEOF,ZD=$DEVICE,ZI=$I,ZT=$T U 0
 W "  X=",$S($L($G(X))>200:$L(X)_":"_$ZWRITE($E(X,1,30)),1:$ZWRITE($G(X,"undef")))," x",ZX," y",ZY," t",ZT," k",$ZWRITE(ZK)," b",$ZWRITE(ZB)," a",ZA," e",ZE," d",$ZWRITE(ZD)," i",$ZWRITE(ZI),! K X U ZI Q
