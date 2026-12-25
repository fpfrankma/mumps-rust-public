read2 ;
 R X W "[",X,"]",$T,! R X:5 W "[",X,"]",$T,! R *X W X," ",$T,! R X#3 W "[",X,"]",! R X W "[",X,"]",!
 R "prompt> ",X,!,"next> ",Y W "[",X,"][",Y,"]",! R X:0 W "[",X,"]",$T,!
 R X(1),^G(2) W X(1),^G(2),$R,! R @"Z" W Z,!
 Q
