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
 Q
A0 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "0> ",!
 D PAIR(1) D K(1) O "s":(CONNECT="127.0.0.1:"_PT_":TCP":ATTACH="c2"):5:"SOCKET" U "s" D K(2) U "s":SOCKET=CH D K(3) H .1 U "s":SOCKET="srv1" D K(4) S C2=$P($KEY,"|",2) U "s":SOCKET="srv1" D K(5) U 0 D SD
 U 0 Q
A1 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "1> ",!
 U "s" W /WAIT(.2) D K(1) U "s":SOCKET="c2" W "to c2" U "s":SOCKET=C2 R X:1 D Z U "s":SOCKET="nosuch"
 U 0 Q
A2 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "2> ",!
 D CL D PAIR(2) U "s":SOCKET="srv2" D K(1) W /WAIT(.2) D K(2) O "d":(CONNECT="127.0.0.1:"_PT_":TCP":ATTACH="d"):5:"SOCKET" U "s" D K(3) W /WAIT(1) D K(4) S DH=$P($KEY,"|",2) U 0 D SD
 U "d" W "x" U "c" W "y" U 0 H .1 U "s" W /WAIT(1) D K(5) W /WAIT(1) D K(6) R X:.3 D Z W /WAIT(1) D K(7) R X:.3 D Z W /WAIT(.1) D K(8)
 U 0 Q
A3 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "3> ",!
 U "d" W "x" U "s":SOCKET=DH W /WAIT(1) D K(1) U "s":SOCKET=CH W /WAIT(1) D K(2) R X:.2 D Z U "s":SOCKET=DH R X:.2 D Z C "d" H .1 W /WAIT(1) D K(3) R X:1 D Z W /WAIT(1) D K(4) C "s":SOCKET=DH D K(5) U 0 D SD
 U 0 Q
A4 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "4> ",!
 U "s" C "s":SOCKET="nosuch"
 U 0 Q
A5 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "5> ",!
 D CL D PAIR(3) C "s":SOCKET=CH D K(1) U 0 D SD C "s":SOCKET="srv3" U 0 D SD
 U "s" W "x"
 U 0 Q
A6 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "6> ",!
 D CL O "s"::"SOCKET" U "s" D K(1) U 0 D SD U "s" R X:1
 U 0 Q
A7 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "7> ",!
 U "s" W /WAIT(1)
 U 0 Q
A8 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "8> ",!
 D CL O "s":(LISTEN="0:TCP":ATTACH="L")::"SOCKET" O "s":(LISTEN="0:TCP":ATTACH="L")::"SOCKET"
 U 0 Q
A9 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "9> ",!
 D CL O "s":(LISTEN="0:TCP":ATTACH="L")::"SOCKET" U "s" S PT=$P($KEY,"|",3) O "s2":(LISTEN=PT_":TCP":ATTACH="L"):1:"SOCKET" U 0 W $T,! D SD
 U 0 Q
A10 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "10> ",!
 D CL S P="c" O P:(CONNECT="127.0.0.1:46999:TCP"):1:"SOCKET" U 0 W $T,! D SD O P:(CONNECT="127.0.0.1:46999:TCP"):0:"SOCKET" U 0 W $T,!
 U 0 Q
A11 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "11> ",!
 D CL O "s":(CONNECT="nohost.invalid:1:TCP"):1:"SOCKET" U 0 W $T
 U 0 Q
A12 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "12> ",!
 D CL O "s":(CONNECT="foo"):1:"SOCKET" U 0 W $T
 U 0 Q
A13 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "13> ",!
 D CL O "s":(CONNECT="127.0.0.1:1:UDP"):1:"SOCKET" U 0 W $T
 U 0 Q
A14 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "14> ",!
 D CL O "s":(LISTEN="x:TCP"):1:"SOCKET" U 0 W $T
 U 0 Q
A15 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "15> ",!
 D CL O "s":(LISTEN="46300"):1:"SOCKET" U 0 W $T
 U 0 Q
A16 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "16> ",!
 D CL D PAIR(4) U "s":SOCKET="srv4" W /LISTEN(3) D K(1) W /LISTEN D K(2) U "s":SOCKET=CH W /LISTEN(9)
 U 0 Q
A17 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "17> ",!
 D CL D PAIR(5) U "s" W /FOO
 U 0 Q
A18 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "18> ",!
 D CL D PAIR(6) U "s" W /WAIT("x") D K(1) U "c" W "a" H .1 U "s" W /WAIT D K(2)
 U 0 Q
A19 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "19> ",!
 D CL O "s":(LISTEN="0:TCP")::"SOCKET" U "s" D K(1) R X:0.1 D Z W "x" D Z
 U 0 Q
A20 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "20> ",!
 D CL O "s":(LISTEN="0:TCP":ATTACH="L":DELIM="|":IOERROR="T":ZFF="zz")::"SOCKET" U "s" S PT=$P($KEY,"|",3) O "c":(CONNECT="localhost:"_PT_":TCP":DELIM="|"):3:"SOCKET" U 0 W $T,! U "s" W /WAIT(2) D K(1) U 0 D SD U "c" D K(2)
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
