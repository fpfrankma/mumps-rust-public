alias2 ;
 S A=1,B=2 D P(.A,.B) ZWR  W "-",!
 D Q(.A) ZWR  W "-",!
 Q
P(X,Y) N A S A=9,X=5 N X S X=6 W X,Y,! K Y S Y=8 D P2(.Y) W Y,! N (Y) S A=1 ZWR  Q
P2(Z) N Y S Y="n",Z=Z+1 W Y,Z,! K (Z) W $D(Y),Z,! Q
Q(C) S C(1)=1 M D=C K C(1) S C="end" N (A) ZWR  S A="in" Q
