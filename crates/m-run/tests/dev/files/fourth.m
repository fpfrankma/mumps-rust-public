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
 Q
A0 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "0> ",!
 ZSY "printf ab\ncd > n.txt" S N="n.txt"
 O N U N R X D Z R X D Z R X D Z C N
 U 0 Q
A1 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "1> ",!
 ZSY "printf ab\ncd > n.txt" S N="n.txt"
 O N U N R X#1 D Z R X D Z R *X D Z R *X D Z R X:0 D Z R X:0 D Z C N
 U 0 Q
A2 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "2> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",! C F
 O F:EXCEPTION="G XX" U F R X D Z R X D Z R X D Z R X D Z
XX S QQ=$ZS,QI=$I U 0 W "EXC ",QQ," ",QI," eof",$ZEOF,!
 C F
 U 0 Q
A3 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "3> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",! C F
 O F U F:EXCEPTION="G XY" R X D Z R X D Z R X D Z R X D Z
XY S QQ=$ZS,QI=$I U 0 W "EXC ",QQ," ",QI," eof",$ZEOF,!
 C F
 U 0 Q
A4 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "4> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",! C F
 O F:(READONLY:RECORDSIZE=7) U F R X#3 D Z R X D Z R X D Z C F O F:(READONLY:RECORDSIZE=4) U F R X#3 D Z R X D Z R X D Z C F
 U 0 Q
A5 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "5> ",!
 S F="c.txt" O F:NEWVERSION U F W "line1",!,"line2",! C F
 O F U F:(WIDTH=20:NOWRAP) U 0 ZSHOW "D" U F:(LENGTH=5:WRAP:WIDTH=30:EXCEPTION="Q") U 0 ZSHOW "D" C F O F:(STREAM:RECORDSIZE=100:VARIABLE:NOWRAP) U 0 ZSHOW "D" C F O F:(FIXED:RECORDSIZE=100) ZSHOW "D" C F O F:(RECORDSIZE=100) ZSHOW "D" C F
 U 0 Q
A6 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "6> ",!
 U 0 W "abc" D Z U 0 W "abc" R X W "x=",$X,",y=",$Y," eof",$ZEOF," k",$ZWRITE($KEY)," X",X,! R X W $X,X,! R X W $X,X," eof",$ZEOF," ",$DEVICE,!
 U 0 Q
A7 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "7> ",!
 S F="c.txt"
 O F:(APPEND:STREAM:NOWRAP) U F W "q" U 0:X=5 W "z",! C F
 U 0 Q
A8 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "8> ",!
 U 0:WIDTH=5 W "abcdefghijkl",! U 0:(WIDTH=80:NOECHO:TERM=$C(1):CTRAP=$C(3):NOESCAPE:PASTHRU:EDITING:CENABLE:CONVERT:FILTER="ESCAPE") W $ZWRITE($KEY),! ZSHOW "D"
 U 0 Q
A9 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "9> ",!
 U 0 W #,"a",*7,/EOF,! 
 U 0 Q
A10 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "10> ",!
 S V="RWD" O "x1.txt":(NEWVERSION:OWNER="RW":GROUP="R":SYSTEM=V) C "x1.txt" ZSY "ls -l x1.txt | cut -c1-10"
 U 0 Q
A11 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "11> ",!
 O "x2.txt":(NEWVERSION) C "x2.txt" ZSY "ls -l x2.txt | cut -c1-10"
 U 0 Q
A12 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "12> ",!
 O "x2.txt" U "x2.txt" W "abc" S $X=0 W "d" C "x2.txt" D DUMP("x2.txt")
 U 0 Q
A13 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "13> ",!
 O "x2.txt":(NEWVERSION) U "x2.txt" W "abc" S $X=0 C "x2.txt" D DUMP("x2.txt")
 U 0 Q
A14 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "14> ",!
 O "x2.txt":(NEWVERSION) U "x2.txt" W "abc",*10 C "x2.txt" D DUMP("x2.txt")
 U 0 Q
A15 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "15> ",!
 O "x2.txt":(NEWVERSION:VARIABLE) U "x2.txt" W "abc" C "x2.txt" D DUMP("x2.txt")
 U 0 Q
A16 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "16> ",!
 O "x2.txt":(NEWVERSION:STREAM) U "x2.txt" W "abc" U 0 ZSY "cat x2.txt;echo ." H 0.1 C "x2.txt" D DUMP("x2.txt")
 U 0 Q
A17 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "17> ",!
 O "x2.txt":(NEWVERSION:STREAM) U "x2.txt" W "abc",! U 0 O "x2b":(READONLY) 
 U 0 Q
A18 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "18> ",!
 S A="x2.txt" O A O A::0 W "T",$T,! O A::0 W "T",$T,! O A:(READONLY):1 W "T",$T,! C A O A:::"FOO" C A
 U 0 Q
A19 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "19> ",!
 S A="x5.txt" O A:NEWVERSION O A:READ U A C A
 U 0 Q
A20 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "20> ",!
 S A="x5.txt" O A,"x3.txt":NEWVERSION U A,"x3.txt" W $I C A,"x3.txt"
 U 0 Q
A21 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "21> ",!
 K X S A="x6.txt" O A:(NEWVERSION:FIXED:RECORDSIZE=8:PAD=48) U A W "ab",! C A D DUMP(A) O A:(READONLY:FIXED:RECORDSIZE=8:PAD=48) U A R X D Z R X D Z C A
 U 0 Q
ER S EE=$ZS,EI=$I,EC=$EC,EZ=$ZEOF,ED=$DEVICE,EA=$ZA U 0 C:EI]1 EI W "  ERR ",EE," I=",EI," EC=",EC," eof",EZ," a",EA," d",ED,! S $EC="" Q
DUMP(F) N S,X,OI S S="",OI=$I O F:(READONLY:FIXED:RECORDSIZE=1:NOWRAP) U F F  R X#1 Q:$ZEOF  S S=S_X
 C F U OI W "  file ",F,"=",$S($L(S)>200:$L(S)_":"_$ZWRITE($E(S,1,60))_".."_$ZWRITE($E(S,$L(S)-60,$L(S))),1:$ZWRITE(S)),! Q
Z N ZX,ZY,ZK,ZB,ZA,ZE,ZD,ZI,ZT S ZX=$X,ZY=$Y,ZK=$KEY,ZB=$ZB,ZA=$ZA,ZE=$ZEOF,ZD=$DEVICE,ZI=$I,ZT=$T U 0
 W "  X=",$S($L($G(X))>200:$L(X)_":"_$ZWRITE($E(X,1,30)),1:$ZWRITE($G(X,"undef")))," x",ZX," y",ZY," t",ZT," k",$ZWRITE(ZK)," b",$ZWRITE(ZB)," a",ZA," e",ZE," d",$ZWRITE(ZD)," i",$ZWRITE(ZI),! K X U ZI Q
