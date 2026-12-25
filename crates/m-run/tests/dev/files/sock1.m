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
 Q
A0 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "0> ",!
 D PAIR(1) D K(1) U "c" D K(2) W "abc" U "s" R X:.3 D Z U "c" W "def",! U "s" R X:.3 D Z U "c" W #,"g",?5,"h",*65,$C(9),! D Z U "s" R X:.3 D Z R X#4:.1 D Z R *X:.1 D Z U 0 D SD
 U 0 Q
A1 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "1> ",!
 D CL D PAIR(2) U "s":DELIM="," U "c" W "a,bb,,c" D Z U "s" R X:1 D Z R X:1 D Z R X:1 D Z R X:.2 D Z W 1,!,2 D Z U "c" R X:.2 D Z
 U 0 Q
A2 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "2> ",!
 D CL D PAIR(3) U "s":DELIM=$C(13,10)_":"_"xy" U "c" W "a"_$C(13,10)_"bxyc"_$C(10)_"d"_$C(13) U "s" R X:1 D Z R X:1 D Z R X:.2 D Z W 1,! U "c" R X:.2 D Z
 U 0 Q
A3 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "3> ",!
 U "c" W "q",! U "s":(DELIM=$C(10):DELIM=$C(13)) R X:.2 D Z U "s":NODELIM U "c" W "abcdef" U "s" R X#2:1 D Z R *X:1 D Z R X#2:1 D Z R X:.2 D Z R *X:0 D Z R X:0 D Z R X#3:0 D Z
 U 0 Q
A4 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "4> ",!
 D CL D PAIR(4) U "c" W "left",! C "c" U "s":DELIM=$C(10) R X:1 D Z R X:1 D Z D K(3) R *X:1 D Z R X#2:1 D Z
 U 0 Q
A5 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "5> ",!
 D CL D PAIR(5) C "c" H .1 U "s":(IOERROR="T":EXCEPTION="S A=$ZS,B=$DEVICE U 0 W ""EXC "",A,"" "",B,! ZG "_$ZL_":XX") R X:1 D Z U 0 W "never?",!
XX U 0 W "xx",! D SD
 U 0 Q
A6 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "6> ",!
 D CL D PAIR(6) U "c" W "abc" U "s" D T0 R X:3 D T("R:3") U "c" W "abc" U "s" R X D T("R") U "c" W "abcdef" U "s" D T0 R X#3:3 D T("R#3") R X#9:1 D T("R#9") R X:0 D T("R:0") U "c" W "xyz" H .1 U "s" D T0 R X:0 D T("R:0") R X:1 D T("R:1")
 U 0 Q
A7 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "7> ",!
 U "s":DELIM=$C(10) U "c" W "abc" U "s" D T0 R X:1 D T("R:1") U "c" W "ab",$C(10) U "s" D T0 R X:3 D T("R:3") R X#2:1 D T("R#2") U "c" W "abcd" U "s" D T0 R X#2:1 D T("R#2") R X#2:1 D T("R#2") R *X:1 D T("*") U "c" W $C(10) U "s" D T0 R *X:1 D T("*"),Z
 U 0 Q
A8 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "8> ",!
 D CL D PAIR(7) U "c" W "abc" U "s" R X:1 D Z W "de" D Z U "c" R X:1 D Z U "s" W "f" D Z U "c" W "q" D Z U "s" R X:1 D Z U "c" R X:1 D Z
 U 0 Q
A9 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "9> ",!
 D CL D PAIR(8) U "s":DELIM=$C(10) U "c" W "ab"_$C(10)_"cd"_$C(10) U "s" R X#2:1 D Z R X#2:1 D Z R X#3:0 D Z R X:0 D Z U "c" W "xyz"_$C(10) H .1 U "s" R X:0 D Z U "c" W "xyz"_$C(10) H .1 U "s" R *X:0 D Z R X#9:0 D Z
 U 0 Q
A10 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "10> ",!
 D CL D PAIR(9) U "s":DELIM="abc" U "c" W "xxab" U "s" R X:.3 D Z U "c" W "c12abc" U "s" R X:.3 D Z U "c" W "12345abc" U "s" R X#3:.3 D Z R X#2:.3 D Z R X#2:.3 D Z
 U 0 Q
A11 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "11> ",!
 D CL D PAIR(10) U "s":DELIM="" U 0 D SD U "s":DELIM="a::b" U 0 D SD U "s":(EXCEPTION="S A=""q""":DELIM=$C(13,10)_":x") U 0 D SD W $ZSOCKET("s","DELIMITER",1),!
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
T(L) S T1=$ZH,T1=$P(T1,",",2)-$P(T0,",",2)+(($P(T1,",",3)-$P(T0,",",3))/1E6) N ZI,TT S ZI=$I,TT=$T U 0 W "  ",L," took ",$S(T1<.6:0,T1<1.6:1,1:T1)," t",TT," X=",$ZWRITE($G(X,"undef")),! K X S T0=$ZH U ZI Q
T0 S T0=$ZH Q
J1 ; a job with a socket as its principal device
 S O=$P_"|"_$I_"|"_$KEY_"|"_$DEVICE_"|"_$X_","_$Y_"|"_$ZWRITE($ZB) R X:3 S O=O_"|"_$ZWRITE(X)_"|"_$T U $P:(DELIM=$C(10)) W "from job ",O,!
 ZSHOW "D" R X:3 W "got ",$ZWRITE(X),"|",$ZWRITE($KEY),! H
J2 ; input only
 R X:3 W "J2 ",X,"|",$P,"|",$I,! ZSHOW "D" H
