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
 Q
A0 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "0> ",!
 F A="a","a.","a.b","/x/y",".","" W A," => ",$ZPARSE(A,"","/d/e/f.g","/h/i/j.k"),"|",$ZPARSE(A,"","f.g"),"|",$ZPARSE(A,"","./",".m"),"|",$ZPARSE(A,"","*.m"),"|",$ZPARSE(A,"","","/q/r.s"),"|",$ZPARSE(A,"NAME","","/q/r.s"),"|",$ZPARSE(A,"TYPE",".x"),!
 U 0 Q
A1 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "1> ",!
 W $ZPARSE("a","","c.d","x.s"),"|",$ZPARSE("a","","c","x.s"),"|",$ZPARSE("a","",,"x.s"),"|",$ZPARSE("","","c","x.s"),"|",$ZPARSE("","",".","x.s"),"|",$ZPARSE("a.","","","x.s"),"|",$ZPARSE("..")=$ZPARSE("../"),!
 U 0 Q
A2 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "2> ",!
 O "p0":(NEWVERSION:OWNER=$E("RWD",1,9)) C "p0"
 U 0 Q
A3 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "3> ",!
 O "p1":(NEWVERSION:OWNER="rwx") C "p1" W "ok"
 U 0 Q
A4 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "4> ",!
 O "p2":(NEWVERSION:WORLD="") C "p2" W "ok"
 U 0 Q
A5 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "5> ",!
 O "p3":(NEWVERSION:SYSTEM=$E("Q",1,9)) C "p3"
 U 0 Q
A6 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "6> ",!
 O "p4":(NEWVERSION:GROUP=$E("R W",1,9)) C "p4"
 U 0 Q
A7 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "7> ",!
 O "/dev/null" U "/dev/null" R X D Z R X
 U 0 Q
A8 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "8> ",!
 U "/dev/null" R X D Z
 U 0 Q
A9 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "9> ",!
 O "/dev/null" U "/dev/null" R X D Z
 U 0 Q
A10 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "10> ",!
 O "n":NEWVERSION U "n" W "a",! U "n":REWIND R X D Z R X D Z R X D Z R X
 U 0 Q
A11 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "11> ",!
 O "n" U "n" R X D Z
 U 0 Q
A12 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "12> ",!
 U "n" R X D Z
 U 0 Q
A13 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "13> ",!
 O "n" U "n" W "b",! D Z W "c",! D Z R X D Z
 U 0 Q
A14 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "14> ",!
 U 0 W $ZIO O "zz":NEWVERSION U "zz" W 1 S A=$ZIO U 0 W A,! C "zz"
 U 0 Q
A15 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "15> ",!
 O "p":(COMMAND="echo ""hi""":EXCEPTION="S A=""b""")::"PIPE" ZSHOW "D" U "p" R X U 0 C "p" W $ZCLOSE,X,!
 U 0 Q
A16 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "16> ",!
 O "q.txt":(NEWVERSION) U "q.txt" W "a",! W ! D Z W # D Z U "q.txt":REWIND R X D Z R X D Z R X D Z R X D Z W ! D Z C "q.txt"
 U 0 Q
A17 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "17> ",!
 O "nosuch.txt":(READONLY):2 W $T,$ZEOF,$DEVICE,!
 U 0 Q
A18 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "18> ",!
 O "ro.txt":NEWVERSION U "ro.txt" W "x",! C "ro.txt" O "ro.txt":READONLY U "ro.txt" R X D Z C "ro.txt"
 U 0 Q
A19 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "19> ",!
 O "ro.txt":(READONLY:NEWVERSION) U "ro.txt" R X D Z C "ro.txt" D DUMP("ro.txt")
 U 0 Q
A20 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "20> ",!
 O "nn.txt":(READONLY:NEWVERSION)
 U 0 Q
A21 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "21> ",!
 O "sub/a.txt":NEWVERSION
 U 0 Q
A22 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "22> ",!
 ZSY "mkdir sub" O "sub"
 U 0 Q
A23 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "23> ",!
 O "sub/a.txt":NEWVERSION U "sub/a.txt" W 1 C "sub/a.txt" S $ZD="sub" D DUMP("a.txt") S $ZD=".." D DUMP("sub/a.txt")
 U 0 Q
A24 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "24> ",!
 O "f.txt":(NEWVERSION:FOLLOW) U "f.txt" W "a",! U "f.txt":REWIND R X D Z R X:0 D Z R X:1 D Z U "f.txt":NOFOLLOW R X:1 D Z C "f.txt"
 U 0 Q
A25 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "25> ",!
 S V="$XDIR/v.txt" O V:READONLY
 U 0 Q
A26 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "26> ",!
 S F="t.txt" O F:NEWVERSION U F W "abc",! C F O F:TRUNCATE U F D Z C F D DUMP(F) O F:(APPEND:TRUNCATE) C F
 U 0 Q
ER S EE=$ZS,EI=$I,EC=$EC,EZ=$ZEOF,ED=$DEVICE,EA=$ZA U 0 C:EI]1 EI W "  ERR ",EE," I=",EI," EC=",EC," eof",EZ," a",EA," d",ED,! S $EC="" Q
DUMP(F) N S,X,OI S S="",OI=$I O F:(READONLY:FIXED:RECORDSIZE=1:NOWRAP) U F F  R X#1 Q:$ZEOF  S S=S_X
 C F U OI W "  file ",F,"=",$S($L(S)>200:$L(S)_":"_$ZWRITE($E(S,1,60))_".."_$ZWRITE($E(S,$L(S)-60,$L(S))),1:$ZWRITE(S)),! Q
Z N ZX,ZY,ZK,ZB,ZA,ZE,ZD,ZI,ZT S ZX=$X,ZY=$Y,ZK=$KEY,ZB=$ZB,ZA=$ZA,ZE=$ZEOF,ZD=$DEVICE,ZI=$I,ZT=$T U 0
 W "  X=",$S($L($G(X))>200:$L(X)_":"_$ZWRITE($E(X,1,30)),1:$ZWRITE($G(X,"undef")))," x",ZX," y",ZY," t",ZT," k",$ZWRITE(ZK)," b",$ZWRITE(ZB)," a",ZA," e",ZE," d",$ZWRITE(ZD)," i",$ZWRITE(ZI),! K X U ZI Q
