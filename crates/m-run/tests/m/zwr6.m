zwr6 ;zwrite
 S A=1,A("x")="q""r",A(1,2)=$C(9)_"ab"_$C(0,1)_"z",A(1,2,3)=4,B=.5
 S ^G=1,^G(1)=2,^G(1,"b")=3 ZWR ^G(1,*) W $R,!
 D X(.A) ZWR $ZTRAP
 S X="A(1,2)" ZWR @X S X="A" ZWR @X S X="A(1,*)" ZWR @X S X="A(1:2)" ZWR @X
 ZSHOW "V" W "--",!
 ZSHOW "V":Q ZWR Q W "--",! K Q
 ZSHOW "S" D Y ZSHOW "SV":Z ZWR Z K Z
 D E("ZWR ZZ"),E("ZWR ZZ(1)"),E("ZWR A(77)"),E("ZWR A(77,*)"),E("ZWR ^ZZ"),E("ZWR ^G(9)"),E("ZWR 1"),E("ZSHOW ""Q"""),E("ZSHOW 1")
 L ^A(1),+B:1 ZA ^A(1) ZSHOW "L" L  ZSHOW "L" W "--",!
 S X="$C(1)_""a""" ZWR @X
 ZWR:0  ZWR A(1),B
 Q
X(P) S P(9)=1 ZWR  Q
Y ZSHOW "S":^S ZWR ^S X "ZSHOW ""S""" S Y=$$Y1 Q
Y1() ZSHOW "S" Q 1
E(C) N $ET S $ET="W ""ERR "",$P($ZS,"","",2,9),! S $EC=""""" W C,": " X C W ! Q
