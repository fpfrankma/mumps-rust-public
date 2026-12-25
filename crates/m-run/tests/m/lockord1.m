lockord1 ;
 L +^A L +^B L +^C ZSHOW "L" W ! L
 L (^A,^B,^C) ZSHOW "L" W ! L
 L +^A,+^B,+^C ZSHOW "L" W ! L
 L +(^A,^B) L +^C ZSHOW "L" W ! L
 L +^A,+^B L +^C,+^A ZSHOW "L" W ! L +^D L -^B ZSHOW "L" W ! L
 F I=1:1:5 L +^A(I)
 ZSHOW "L" W ! L -^A(3) L +^A(3) L +^A(1) ZSHOW "L" W ! L
 L +X,+^B ZA ^C L +A ZSHOW "L" W ! ZD
 L +^A(1),+^B L  L +^A(1),+^B ZSHOW "L" W ! L
 L +^A(1) L  L +^A(1),+^B ZSHOW "L" W ! L
 L +^B L  L +^A,+^B ZSHOW "L" W ! L  L +^B,+^A ZSHOW "L" W !
