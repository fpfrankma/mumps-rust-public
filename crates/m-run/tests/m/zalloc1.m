zalloc1 ;
 ZA ^A,^A ZSHOW "L" ZD ^A ZSHOW "L" W "--1",!
 ZA ^A L +^A,+^A ZSHOW "L" L -^A ZSHOW "L" ZD  ZSHOW "L" L  ZSHOW "L" W "--2",!
 L +^A,+^A(1) L ^B ZSHOW "L" L ^B ZSHOW "L" L +(^C,D(1,"x")) ZSHOW "L" L -(^B,^C) ZSHOW "L" L -NO ZSHOW "L" W "--3",!
 ZA ^Z L ^B ZSHOW "L" L  ZD ^NO ZSHOW "L" W "--4",!
 S A(1,2)=3 D E("ZWR A(1)"),E("ZWR A(1,2),B"),E("ZWR A(,3)"),E("ZWR A(1,2,3)"),E("ZWR ^NO(1,*)"),E("ZWR ?1""Q"""),E("ZWR A(1,*,2)"),E("ZWR A(""a"":1)"),E("S X=""?1""""A"""""" ZWR @X"),E("ZWR ^(1,*)"),E("ZWR ^?1""A""")
 S ^AA(1)=2,^AB=3 D E("ZWR ^?1""A""1E"),E("ZWR ^AA(1:2)") S Z=$J
 X "ZSHOW ""S"":^S" ZWR ^S
 D V ZWR X W "--5",! S X=$ZJOBEXAM("/dev/null") W $P(X,"_DMP"),!
 X "D VV"
 W $ZWRITE("a"_$C(10)),!
 Q
V X "X ""ZSHOW """"S"""":X""" Q
VV ZSHOW "S" S X=$$VX Q
VX() D
 . ZSHOW "S"
 Q 1
E(C) N $ET S $ET="W ""ERR "",$P($ZS,"","",2,9),! S $EC=""""" W C,": " X C W ! Q
