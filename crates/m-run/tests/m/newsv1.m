newsv1 S $ZYERROR="y" I 1 D A W $T,$ZYER,! D B W $T,!
 S $ZYERROR="" N $ET S $ET="W $P($ZS,"","",2,9),! S $EC="""""
 D C,D,E Q
A N $ZYERROR,$T S $ZYERROR="x" I 0 W $T,$ZYER," " Q
B N $ESTACK,$TEST W $T I 0 W $ES D B1 Q
B1 W $ES N $ES W $ES Q
C X "N $X" Q
D X "N $H" Q
E X "S $H=1" Q
