zwr3 S A(1,2)=3 D X(.A) W "--",!
 ZWR $TL,$EC,$ZLEVEL,$TEST
 D E("ZWR ZZ"),E("ZWR ZZ(1)"),E("ZWR A(1)"),E("ZWR A(1,2),B"),E("ZWR A(,3)"),E("ZWR A(1,2,3)")
 D E("ZWR ^NO"),E("ZWR ^NO(1,*)"),E("ZWR ?1""Q"""),E("ZWR A(""a"":1)"),E("ZWR ^(1,*)"),E("ZWR A(77,*)")
 Q
X(P) S P(9)=1,P=2 ZWR
 Q
E(C) N $ET S $ET="W ""ERR "",$P($ZS,"","",2,9),! S $EC=""""" W C,": " X C W ! Q
