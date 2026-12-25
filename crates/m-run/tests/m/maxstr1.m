maxstr1 N $ET S $ET="W $P($ZS,"","",2,9),"" "",$EC,! S $EC="""""
 S $P(A,"x",1048577)="" W $L(A),!
 D A,B,C,D,E W $L(A) Q
A S B=A_"y" W "no" Q
B S $P(B,"x",1048578)="" W "no" Q
C S B=$J("a",1048576) W $L(B)," " S B=$J("a",1048577) W "no" Q
D S $E(A,1048577)="z" W "no" Q
E S B=A,$P(B,"x",3)="ab" W "no" Q
