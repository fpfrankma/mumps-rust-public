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
 Q
A0 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "0> ",!
 D PAIR(1) U "c":(WIDTH=5:WRAP) U "c" W "abcdefghijkl" D Z U "s" R X:1 D Z U "c":NOWRAP W "abcdefghijkl" D Z U "s" R X:1 D Z
 U "c":(WIDTH=0:LENGTH=3) W "ab",!,"cd",!,"e",!,"f" D Z U "c":WRAP W "ABCDEFGHIJK" D Z U 0 D SD U "s" R X:1 D Z
 U 0 Q
A1 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "1> ",!
 D CL D PAIR(2) U "c":(ZFF="<FF>":DELIM="|") W "ab",#,"cd",! D Z U "s" R X:1 D Z U "c" W "x",!!,"y",*13,*10,"z",?20,"q" D Z U 0 D SD U "s" R X:1 D Z U "c":(ZNODELAY:ZBFSIZE=4000:ZIBFSIZE=4000:NODELIM:ZNOFF) W #,"ab",! U 0 D SD U "s" R X:1 D Z
 U 0 Q
A2 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "2> ",!
 D CL D PAIR(3) U "c" W "left" C "c" U "s" R X:1 D Z
 D CL D PAIR(4) U "c" W "left" U 0 C "c" U "s" R X:1 D Z
 D CL D PAIR(5) U "c" W "left" H .3 U "s" R X:1 D Z
 D CL D PAIR(6) U "c":DELIM=$C(10) W "left",!,"x" C "c" U "s" R X:1 D Z
 U 0 Q
A3 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "3> ",!
 D CL D PAIR(7) U "c":(DELIM="|":WIDTH=5) W "abcdefghijkl",!,"xy",?12,"z" D Z U "s" R X:1 D Z U "c":(WIDTH=255:WRAP) W $J("",300),"x" D Z U "s" R X:1 S X=$L(X)_"/"_$F(X,"|")_"/"_$F(X,"x") D Z
 U 0 Q
A4 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "4> ",!
 D CL D PAIR(8) U "s":(SOCKET="srv8":DELIM="q") U 0 D SD C "s":(SOCKET="srv8":SOCKET=CH) D SD
 U 0 Q
A5 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "5> ",!
 D CL D PAIR(9) O "s":(DELIM="z":EXCEPTION="S B=1")::"SOCKET" U 0 D SD U "s":EXCEPTION=""
 U 0 Q
A6 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "6> ",!
 D CL D PAIR(10) U "s" S $X=3,$Y=4 D Z U "c":(X=5:Y=6) D Z
 U 0 Q
A7 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "7> ",!
 D CL D PAIR(11) U "s":(IOERROR="T") C "c" H .1 R X:1 D Z R X:1 D Z
 U 0 Q
A8 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "8> ",!
 D CL D PAIR(12) U "s":(IOERROR="T") C "c" H .1 R *X:1 D Z R X#1:1 D Z
 U 0 Q
A9 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "9> ",!
 D CL D PAIR(13) U "s" C "c" H .1 W "abc",! D Z H .1 W "abc",! D Z W "abc",! D Z R X:1 D Z
 U 0 Q
A10 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "10> ",!
 D CL D PAIR(14) U "s":(IOERROR="T") C "c" H .1 W "abc",! D Z H .1 W "abc",! D Z
 U 0 Q
A11 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "11> ",!
 D CL D PAIR(15) U 0 F K="NUMBER","CURRENTINDEX" W K,"=",$ZSOCKET("s",K),!
 F K="DELIMITER","HOWCREATED","INDEX","IOERROR","LOCALADDRESS","MOREREADTIME","PARENT","PROTOCOL","REMOTEADDRESS","SOCKETHANDLE","STATE","TLS","ZBFSIZE","ZDELAY","ZFF","ZIBFSIZE" W K,"=",$ZSOCKET("s",K,0),"|",$ZSOCKET("s",K,1),"|",$ZSOCKET("s",K),"|",$ZSOCKET("c",K,0),!
 W $ZSOCKET("s","LOCALPORT",0)=PT,$ZSOCKET("s","LOCALPORT",1)=PT,$ZSOCKET("c","REMOTEPORT",0)=PT,$ZSOCKET("c","LOCALPORT",0)=$ZSOCKET("s","REMOTEPORT",1),!
 U 0 Q
A12 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "12> ",!
 U "c":(DELIM="a":ZFF="f":IOERROR="T":MOREREADTIME=50:ZNODELAY) U 0 F K="DELIMITER","ZFF","IOERROR","MOREREADTIME","ZDELAY" W K,"=",$ZSOCKET("c",K,0),!
 U 0 Q
A13 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "13> ",!
 W $ZSOCKET("s","FOO",0)
 U 0 Q
A14 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "14> ",!
 D CL D PAIR(16) U 0 W $ZSOCKET("s","STATE",9),"|",!
 U 0 Q
A15 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "15> ",!
 W $ZSOCKET("zz","STATE",0),"|"
 U 0 Q
A16 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "16> ",!
 W $ZSOCKET(0,"STATE",0),"|"
 U 0 Q
A17 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "17> ",!
 D CL D PAIR(17) U "c":(DELIM="ab:cd") U 0 W $ZSOCKET("c","DELIMITER",0),"|",$ZSOCKET("c","DELIMITER",0,1),"|",$ZSOCKET("c","DELIMITER",0,0),"|",$ZSOCKET("c","DELIMITER",0,2),"|",!
 U 0 Q
A18 N $ES,$ET,X I 1 S $ET="G ER" W:$X ! W "18> ",!
 D CL D PAIR(18) U "s":ZNOD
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
