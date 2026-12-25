new5 ;
 S A=1,A(1)=2,B=3 D  ZWR  W "-",!
 . N A S A=5 N A W $D(A) S A=6 N B,C S C=1 ZWR
 D  ZWR  W "-",!
 . N  S Z=1 ZWR  D
 .. N (Z) S Z=2,Y=1 ZWR
 . W Z,$D(Y),!
 S N="A,B" N @N W $D(A),$D(B),! S A=4
 X "N A S A=7 W A" W A,! F I=1:1:2 N I2 S I2=I W I2
 W ! N:0 A W $D(A) N:1 A W $D(A),!
 Q
