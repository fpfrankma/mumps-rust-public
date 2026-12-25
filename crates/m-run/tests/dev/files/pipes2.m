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
 S P="p" O P:(COMMAND="cat | sort | uniq":PARSE)::"PIPE" U P W "b",!,"a",!,"b",! W /EOF F  R X Q:$ZEOF  U 0 W X,! U P
 C P
 U 0 Q
A1 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "1> ",!
 S P="p" O P:(COMMAND="echo $0 | wc -l":SHELL="/bin/sh")::"PIPE" U P R X D Z C P
 U 0 Q
A2 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "2> ",!
 S P="p" O P:(COMMAND="cat":WRITEONLY)::"PIPE" U P W "abc",! H 1 D Z R X D Z
 U 0 Q
A3 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "3> ",!
 S P="p" O P:(COMMAND="cat":READONLY)::"PIPE" U P W "abc",! D Z
 U 0 Q
A4 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "4> ",!
 S P="p" O P:(COMMAND="sleep 1; echo late":READONLY)::"PIPE" U P R X:0.2 D Z R X:9 D Z R X#1:5 D Z C P
 U 0 Q
A5 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "5> ",!
 S P="p" O P:(COMMAND="printf abcdef; sleep 1; printf ghi":READONLY)::"PIPE" U P H .4 R X#3 D Z R X:0.2 D Z R X#2:5 D Z R X:5 D Z C P
 U 0 Q
A6 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "6> ",!
 S P="p" O P:(COMMAND="printf ab; sleep 1; echo cd":READONLY)::"PIPE" U P H .4 R *X D Z R *X:0 D Z R *X:0 D Z R *X:5 D Z C P
 U 0 Q
A7 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "7> ",!
 S P="p" O P:(COMMAND="cat >o1.txt")::"PIPE" U P W "abc",#,"def",!!,"x" D Z C P W $ZCLOSE,! D DUMP("o1.txt")
 U 0 Q
A8 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "8> ",!
 S P="p" O P:(COMMAND="cat >o2.txt":FIXED:RECORDSIZE=5)::"PIPE" U P W "abc" D Z W !,"abcdefgh" D Z C P W $ZCLOSE,! D DUMP("o2.txt")
 U 0 Q
A9 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "9> ",!
 S P="p" O P:(COMMAND="cat >o3.txt":RECORDSIZE=5:WRAP)::"PIPE" U P W "abcdefgh" D Z C P W $ZCLOSE,! D DUMP("o3.txt")
 U 0 Q
A10 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "10> ",!
 S P="p" O P:(COMMAND="echo 1")::"PIPE" O P:(COMMAND="echo 2")::"PIPE" U P R X D Z C P
 U 0 Q
A11 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "11> ",!
 S P="p" O P:(COMMAND="echo 1") U 0 W "?",! C P
 U 0 Q
A12 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "12> ",!
 S P="p" O P::"PIPE"
 U 0 Q
A13 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "13> ",!
 S P="p" O P:(COMMAND="")::"PIPE"
 U 0 Q
A14 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "14> ",!
 S P="p" O P:(SHELL="/bin/sh")::"PIPE"
 U 0 Q
A15 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "15> ",!
 S P="p" O P:(COMMAND="kill -9 $$":READONLY)::"PIPE" U P R X:5 D Z C P W $ZCLOSE,!
 U 0 Q
A16 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "16> ",!
 S P="p" O P:(COMMAND="exit 0":READONLY)::"PIPE" H 1 U P W $L($KEY)>1," ",$KEY=+$KEY D Z C P W $ZCLOSE,!
 U 0 Q
A17 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "17> ",!
 S P="p" O P:(COMMAND="sleep 30":INDEPENDENT:READONLY)::"PIPE" S H=$H C P W $ZCLOSE," ",$P($H,",",2)-$P(H,",",2)<9,!
 U 0 Q
A18 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "18> ",!
 S P="p" O P:(COMMAND="true")::"PIPE" H 1 U P W "abc",! D Z
 U 0 Q
A19 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "19> ",!
 C "p" S P="p" O P:(COMMAND="cat":EXCEPTION="G XX")::"PIPE" U P W /EOF D Z R X D Z R X D Z
XX U 0 W "EXC ",$ZS,! C P Q
 U 0 Q
A20 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "20> ",!
 C "p" S P="p" O P:(COMMAND="cat")::"PIPE" U P W /EOF W "more",! D Z C P
 U 0 Q
A21 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "21> ",!
 C "p" S P="p" O P:(COMMAND="printf 'a\r\nb\tc\n'":READONLY)::"PIPE" U P R X D Z R X D Z C P
 U 0 Q
A22 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "22> ",!
 O "/dev/null" U "/dev/null" W "abc",! D Z R X D Z R X D Z C "/dev/null"
 U 0 Q
A23 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "23> ",!
 ZSY "exit 3" W $ZSYSTEM,! ZSY "echo hi" W $ZSYSTEM,! ZSY "kill -9 $$" W $ZSYSTEM,!
 U 0 Q
A24 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "24> ",!
 C "p" S P="p" O P:(COMMAND="kill -9 $$":READONLY)::"PIPE" H 1 U P C P W $ZCLOSE,! ZSY "kill -15 $$" W $ZSYSTEM,! ZSY "exit 130" W $ZSYSTEM,!
 U 0 Q
A25 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "25> ",!
 O "p":(COMMAND="cat; echo err >&2":WRITEONLY:STDERR="e")::"PIPE" U "p" W "abc",! W /EOF H 1 D Z U "e" R X
 C "p"
 U 0 Q
ER S EE=$ZS,EI=$I,EC=$EC,EZ=$ZEOF,ED=$DEVICE,EA=$ZA U 0 C:EI]1 EI W "  ERR ",EE," I=",EI," EC=",EC," eof",EZ," a",EA," d",ED,! S $EC="" Q
DUMP(F) N S,X,OI S S="",OI=$I O F:(READONLY:FIXED:RECORDSIZE=1:NOWRAP) U F F  R X#1 Q:$ZEOF  S S=S_X
 C F U OI W "  file ",F,"=",$S($L(S)>200:$L(S)_":"_$ZWRITE($E(S,1,60))_".."_$ZWRITE($E(S,$L(S)-60,$L(S))),1:$ZWRITE(S)),! Q
Z N ZX,ZY,ZK,ZB,ZA,ZE,ZD,ZI,ZT S ZX=$X,ZY=$Y,ZK=$KEY,ZB=$ZB,ZA=$ZA,ZE=$ZEOF,ZD=$DEVICE,ZI=$I,ZT=$T U 0
 W "  X=",$S($L($G(X))>200:$L(X)_":"_$ZWRITE($E(X,1,30)),1:$ZWRITE($G(X,"undef")))," x",ZX," y",ZY," t",ZT," k",$ZWRITE(ZK)," b",$ZWRITE(ZB)," a",ZA," e",ZE," d",$ZWRITE(ZD)," i",$ZWRITE(ZI),! K X U ZI Q
