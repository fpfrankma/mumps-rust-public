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
 Q
A0 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "0> ",!
 S P="p" O P:(COMMAND="cat")::"PIPE" U P W "abc",! D Z R X D Z W "x",!,"y",! R X D Z R X D Z R X:0 D Z C P W $ZCLOSE,!
 U 0 Q
A1 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "1> ",!
 S P="p" O P:(COMMAND="cat")::"PIPE" U P W "abc" W /EOF R X D Z R X D Z C P W $ZCLOSE,!
 U 0 Q
A2 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "2> ",!
 S P="p" O P:(COMMAND="echo a; echo b; exit 3":READONLY)::"PIPE" U P R X D Z R X D Z R X D Z C P W $ZCLOSE,!
 U 0 Q
A3 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "3> ",!
 S P="p" O P:(COMMAND="exit 5":READONLY)::"PIPE" U P R X:9 D Z C P W $ZCLOSE,!
 U 0 Q
A4 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "4> ",!
 S P="p" O P:(COMMAND="echo out; echo err >&2":STDERR="e")::"PIPE" U P R X D Z U "e" R X D Z R X D Z C P W $ZCLOSE,!
 U 0 Q
A5 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "5> ",!
 S P="p" O P:(COMMAND="echo out; echo err >&2":STDERR="e2")::"PIPE" U P R X D Z C P S X=$ZCLOSE U 0 ZSHOW "D" U "e2"
 U 0 Q
A6 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "6> ",!
 S P="p" O P:(COMMAND="echo err >&2; echo out")::"PIPE" U P R X D Z R X D Z C P
 U 0 Q
A7 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "7> ",!
 S P="p" O P:(COMMAND="nosuchcommand 2>/dev/null")::"PIPE" U P R X D Z C P W $ZCLOSE,!
 U 0 Q
A8 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "8> ",!
 S P="p" O P:(COMMAND="nosuchcommand a b":PARSE)::"PIPE" U 0 W "opened",!
 U 0 Q
A9 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "9> ",!
 S P="p" O P:(COMMAND="nosuchcommand a b":PARSE):1:"PIPE" U 0 W $T,!
 U 0 Q
ER S EE=$ZS,EI=$I,EC=$EC,EZ=$ZEOF,ED=$DEVICE,EA=$ZA U 0 C:EI]1 EI W "  ERR ",EE," I=",EI," EC=",EC," eof",EZ," a",EA," d",ED,! S $EC="" Q
DUMP(F) N S,X,OI S S="",OI=$I O F:(READONLY:FIXED:RECORDSIZE=1:NOWRAP) U F F  R X#1 Q:$ZEOF  S S=S_X
 C F U OI W "  file ",F,"=",$S($L(S)>200:$L(S)_":"_$ZWRITE($E(S,1,60))_".."_$ZWRITE($E(S,$L(S)-60,$L(S))),1:$ZWRITE(S)),! Q
Z N ZX,ZY,ZK,ZB,ZA,ZE,ZD,ZI,ZT S ZX=$X,ZY=$Y,ZK=$KEY,ZB=$ZB,ZA=$ZA,ZE=$ZEOF,ZD=$DEVICE,ZI=$I,ZT=$T U 0
 W "  X=",$S($L($G(X))>200:$L(X)_":"_$ZWRITE($E(X,1,30)),1:$ZWRITE($G(X,"undef")))," x",ZX," y",ZY," t",ZT," k",$ZWRITE(ZK)," b",$ZWRITE(ZB)," a",ZA," e",ZE," d",$ZWRITE(ZD)," i",$ZWRITE(ZI),! K X U ZI Q
