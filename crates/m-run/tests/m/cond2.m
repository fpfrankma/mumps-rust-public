cond2 ;
 S A=1,B=0 W:A "1" W:B "2" S:A X=1 S:B X=2 W X K:B X W $D(X) D:A P D:B P D P:A,P:B,Q:A W !
 X:A "W 3" X:B "W 4" X "W 5":A,"W 6":B W ! G:B Z G Y:B,Z:A W "no"
Y W "Y"
Z W "Z",! N:B X W $D(X) L:B ^A H:B 100 H:A 0 I A W:A "x" W:'A "y" E  W "z"
 W ! W:"1x" "t" W:"x1" "f" W:.1 "u" W:-0 "v" W:"" "w" Q:B  Q:A  W "no"
P W "P" Q
Q W "Q" Q
