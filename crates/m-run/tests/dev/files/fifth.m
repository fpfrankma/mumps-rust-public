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
 Q
A0 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "0> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F R X W "ab" D Z R X D Z R X D Z C F D DUMP(F)
 U 0 Q
A1 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "1> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F R X#3 W "ab" D Z C F D DUMP(F)
 U 0 Q
A2 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "2> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F R X#3 C F D DUMP(F)
 U 0 Q
A3 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "3> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F R X#3 D Z R X#2 D Z R X D Z C F
 U 0 Q
A4 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "4> ",!
 S F="c.txt" O F:NEWVERSION U F W "abcdefghijklmnopqrstuvwxyz",! C F O F:(READONLY:RECORDSIZE=10) U F F I=1:1:6 R X#3 D Z
 C F
 U 0 Q
A5 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "5> ",!
 S F="c.txt" 
 O F:(READONLY:RECORDSIZE=10) U F R X#10 D Z R X#12 D Z R X#10 D Z
 C F
 U 0 Q
A6 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "6> ",!
 S F="c.txt" 
 O F:(READONLY:RECORDSIZE=10:NOWRAP) U F R X#10 D Z R X#12 D Z R X#10 D Z
 C F
 U 0 Q
A7 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "7> ",!
 S F="c.txt" 
 O F:(READONLY) U F R X#26 D Z R X#12 D Z
 C F
 U 0 Q
A8 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "8> ",!
 S F="c.txt" 
 O F:NEWVERSION U F W "abc" R X D Z
 C F D DUMP(F)
 U 0 Q
A9 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "9> ",!
 S F="c.txt" 
 O F:NEWVERSION U F W "abc" U F:REWIND D Z R X D Z
 C F D DUMP(F)
 U 0 Q
A10 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "10> ",!
 S F="c.txt" 
 O F:NEWVERSION U F W "abc" U F:SEEK=1 D Z R X D Z
 C F D DUMP(F)
 U 0 Q
A11 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "11> ",!
 S F="c.txt" 
 O F:NEWVERSION U F W "abcdef",! U F:SEEK=2 W "X" D Z R X D Z
 C F D DUMP(F)
 U 0 Q
A12 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "12> ",!
 S F="c.txt" 
 O F:(NEWVERSION:APPEND) U F W "abcdef",! U F:SEEK=2 W "X" D Z
 C F D DUMP(F)
 U 0 Q
A13 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "13> ",!
 S F="c.txt" 
 O F:(NEWVERSION) U F W "abcdef",! U F:REWIND R X#2 D Z U F:TRUNCATE D Z
 C F D DUMP(F)
 U 0 Q
A14 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "14> ",!
 ZSY "rm -f *.txt; touch b.txt A.txt _x.txt C.txt a1.txt .h.txt; mkdir d.txt" F  S X=$ZSEARCH("*.txt") Q:X=""  W $P(X,"/",$L(X,"/")),","
 W !
 U 0 Q
A15 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "15> ",!
 ZSY "mkdir -p z1 z2;touch z1/b z2/a z1/a" F  S X=$ZSEARCH("z*/*") Q:X=""  W $P(X,"/",$L(X,"/")-1,99),","
 W !,$ZSEARCH("d.txt"),!
 U 0 Q
A16 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "16> ",!
 O "p":(COMMAND="od -c")::"PIPE" U "p" W "a",#,"b",! W /EOF F  R X Q:$ZEOF  U 0 W X,! U "p"
 C "p"
 U 0 Q
A17 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "17> ",!
 O "x1.txt" O "./x1.txt" U "./x1.txt" W "a" U "x1.txt" W "b" U 0 ZSHOW "D" C "x1.txt","./x1.txt" D DUMP("x1.txt")
 U 0 Q
A18 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "18> ",!
 S F="c.txt"
 O F:(NEWVERSION:EXCEPTION="W 1"):0:"" C F
 U 0 Q
A19 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "19> ",!
 S F="c.txt" O F:NEWVERSION U F W "a" C F W $I U F
 U 0 Q
A20 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "20> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F R X:0 D Z R *X:0 D Z R X#3:5 D Z F I=1:1:4 R X:0 D Z
 C F
 U 0 Q
A21 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "21> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F W /EOF D Z C F D DUMP(F)
 U 0 Q
A22 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "22> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F S $X=5 D Z W ?8,"a",! S $Y=7 D Z C F D DUMP(F)
 U 0 Q
A23 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "23> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F:SEEK="ABC" R X D Z U F:SEEK="" R X D Z
 C F
 U 0 Q
A24 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "24> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F:(SEEK=3:READONLY) U F R X D Z C F O F:(SEEK="+3") U F R X D Z C F
 U 0 Q
A25 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "25> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",!,"line3",! C F
 O F U F S $KEY="Q" D Z
 U 0 Q
ER S EE=$ZS,EI=$I,EC=$EC,EZ=$ZEOF,ED=$DEVICE,EA=$ZA U 0 C:EI]1 EI W "  ERR ",EE," I=",EI," EC=",EC," eof",EZ," a",EA," d",ED,! S $EC="" Q
DUMP(F) N S,X,OI S S="",OI=$I O F:(READONLY:FIXED:RECORDSIZE=1:NOWRAP) U F F  R X#1 Q:$ZEOF  S S=S_X
 C F U OI W "  file ",F,"=",$S($L(S)>200:$L(S)_":"_$ZWRITE($E(S,1,60))_".."_$ZWRITE($E(S,$L(S)-60,$L(S))),1:$ZWRITE(S)),! Q
Z N ZX,ZY,ZK,ZB,ZA,ZE,ZD,ZI,ZT S ZX=$X,ZY=$Y,ZK=$KEY,ZB=$ZB,ZA=$ZA,ZE=$ZEOF,ZD=$DEVICE,ZI=$I,ZT=$T U 0
 W "  X=",$S($L($G(X))>200:$L(X)_":"_$ZWRITE($E(X,1,30)),1:$ZWRITE($G(X,"undef")))," x",ZX," y",ZY," t",ZT," k",$ZWRITE(ZK)," b",$ZWRITE(ZB)," a",ZA," e",ZE," d",$ZWRITE(ZD)," i",$ZWRITE(ZI),! K X U ZI Q
