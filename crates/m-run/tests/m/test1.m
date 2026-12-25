test1 ;$TEST
 I 1 W $T
 D S0 W $T I 1 S X=$$X0() W $T,!
 I 1 D
 . I 0
 . W $T
 W $T,!
 I 1 X "I 0" W $T,!
 I 0 W "no"
 E  W "else1",!
 I 1 W "yes" E  W "no"
 W !
 I 1,0,1 W "no"
 W $T,!
 I 1,1 W "both",!
 S T="1,0" I @T W "no"
 W $T,! S T="1=1" I @T W "ind",!
 I  W "bare if",!
 I 0
 I  W "no"
 E  W "e " I 1 W "then ",$T,!
 I "0A" W "no"
 I "1A",'"0E5","+-+1" W "num",!
 L +^A:0 W $T L -^A W $T,!
 Q
S0 I 0
 Q
X0() I 0
 Q 1
