lock2 I 0
 L +^A:0 W $T," " I 0
 L +^A W $T," " I 1
 L -^A:0 W $T," "
 S X="^B(1)" L +@X L +@("C") ZSHOW "L" L -@X ZSHOW "L" L
 S ^G(1,2)=1,X=^G(1,2) L +^H(3) W $R," " W ^(2),! ZSHOW "L" L ^H(4):1 ZSHOW "L"
 L +^X(1):.5,+^Y:1 E  W "no"
 ZSHOW "L" L:0  ZSHOW "L" L:1  ZSHOW "L"
 S X="+^P,+(Q,R):1" L @X ZSHOW "L" S X="^Z" L +^A(1),@X ZSHOW "L"
 L -^Q W $T Q
