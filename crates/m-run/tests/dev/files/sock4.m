A ;
 S $ZT=""
 D A0
 D A1
 D A2
 D A3
 D A4
 D A5
 D A6
 Q
A0 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "0> ",!
 D PAIR(1) U "s":DETACH=CH D K(1) O "n":(ATTACH=CH)::"SOCKET" U "n":ATTACH=CH D K(2) U 0 D SD
 U "c" W "hi" U "n" R X:1 D Z U "n":ATTACH="new" D K(3)
 U 0 Q
A1 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "1> ",!
 D CL D PAIR(2) O "n"::"SOCKET" U "s":DETACH=CH U 0 D SD U "n":ATTACH=CH U "n":DETACH="nosuch"
 U 0 Q
A2 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "2> ",!
 D CL C "n" D PAIR(3) U "s":DETACH=CH S P="""SOCKET:"_CH_"""" X "J J1:(INPUT="_P_":OUTPUT="_P_":ERROR=""/dev/null""):5" U 0 W "T",$T,! U "s" D K(1) U 0 D SD U "c":DELIM=$C(10) W "hello" F I=1:1:14 R X:2 D Z S A=$KEY Q:$ZEOF  W:$G(L)["DELIM"&'$G(S) "second",! S:$G(L)["DELIM" S=1 S L=$G(X)
 U 0 Q
A3 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "3> ",!
 D CL D PAIR(4) U "s":DETACH=CH S P="""SOCKET:"_CH_"""" X "J J2:(INPUT="_P_":OUTPUT=""j2.out"":ERROR=""/dev/null""):5" U "c" W "hello" H 1 ZSY "cat j2.out"
 U 0 Q
A4 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "4> ",!
 D CL J J2:(INPUT="SOCKET:nosuch":OUTPUT="j3.out":ERROR="/dev/null"):1 U 0 W "started ",$T,!
 U 0 Q
A5 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "5> ",!
 K S,L D CL D PAIR(5) U "s":DELIM=$C(13,10) U "c":DELIM=$C(13,10) F I=1:1:200 W "line ",I,!
 S N=0 U "s" F I=1:1:200 R X:2 S N=N+(X=("line "_I)) W $L(X),!
 S M=0 U "c" F I=1:1:200 R X:2 S M=M+X
 U 0 W N," ",M,!
 U 0 Q
A6 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "6> ",!
 D CL D PAIR(6) U "c" F I=1:1:30 W $J(I,1000)
 U "s" S X="" F  R Y#30000:2 S X=X_Y Q:$L(X)'<30000
 U 0 W $L(X)," ",$E(X,29999,30000)," ",$TR($E(X,1,1000)," "),!
 U 0 Q
ER S EE=$ZS,EI=$I,EC=$EC,EZ=$ZEOF,ED=$DEVICE,EA=$ZA U 0 C:EI]1 EI W "  ERR ",EE," I=",EI," EC=",EC," eof",EZ," a",EA," d",ED,! S $EC="" Q
DUMP(F) N S,X,OI S S="",OI=$I O F:(READONLY:FIXED:RECORDSIZE=1:NOWRAP) U F F  R X#1 Q:$ZEOF  S S=S_X
 C F U OI W "  file ",F,"=",$S($L(S)>200:$L(S)_":"_$ZWRITE($E(S,1,60))_".."_$ZWRITE($E(S,$L(S)-60,$L(S))),1:$ZWRITE(S)),! Q
Z N ZX,ZY,ZK,ZB,ZA,ZE,ZD,ZI,ZT S ZX=$X,ZY=$Y,ZK=$KEY,ZB=$ZB,ZA=$ZA,ZE=$ZEOF,ZD=$DEVICE,ZI=$I,ZT=$T U 0
 W "  X=",$S($L($G(X))>200:$L(X)_":"_$ZWRITE($E(X,1,30)),1:$ZWRITE($G(X,"undef")))," x",ZX," y",ZY," t",ZT," k",$ZWRITE(ZK)," b",$ZWRITE(ZB)," a",ZA," e",ZE," d",$ZWRITE(ZD)," i",$ZWRITE(ZI),! K X U ZI Q
PAIR(N) N K O "s":(LISTEN="0:TCP":ATTACH="srv"_N)::"SOCKET" U "s" S PT=$P($KEY,"|",3) O "c":(CONNECT="127.0.0.1:"_PT_":TCP":ATTACH="cli"_N):5:"SOCKET" U "s" W /WAIT(5) S CH=$P($KEY,"|",2) Q
CL C "s" C "c" Q
K(L) S QK=$KEY,QD=$DEVICE,QT=$T,QZ=$ZB N ZI S ZI=$I U 0 W "  @",L," key=",$ZWRITE(QK)," dev=",$ZWRITE(QD)," t",QT," b",$ZWRITE(QZ),! U ZI Q
SD N D,I ZSHOW "D":D F I=1:1 Q:'$D(D("D",I))  I I>2 W "    ",D("D",I),!
 Q
T(L) S T1=$P($ZH,",",2)-$P(T0,",",2) N ZI,TT S ZI=$I,TT=$T U 0 W "  ",L," took ",$S(T1<.6:0,T1<1.6:1,1:T1)," t",TT," X=",$ZWRITE($G(X,"undef")),! K X S T0=$ZH U ZI Q
T0 S T0=$ZH Q
J1 ; a job with a socket as its principal device
 S O=$P_"|"_$I_"|"_$KEY_"|"_$DEVICE_"|"_$X_","_$Y_"|"_$ZWRITE($ZB) R X:3 S O=O_"|"_$ZWRITE(X)_"|"_$T U $P:(DELIM=$C(10)) W "from job ",O,!
 ZSHOW "D" R X:3 W "got ",$ZWRITE(X),"|",$ZWRITE($KEY),! H
J2 ; input only
 R X:3 W "J2 ",X,"|",$P,"|",$I,! ZSHOW "D" H
