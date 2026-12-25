zprint1 ;
 N $ET S $ET="W $P($ZS,"","",3,4),! S $EC="""""
 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W "--",L,! D E
 Q
E N $ET S $ET="W $P($ZS,"","",3,4),! S $EC=""""" 
 X L Q
D ;
 ;ZP X+1:Y
 ;ZP X:X+1
 ;ZP Y:X
 ;ZP X:X+99
 ;ZP +2:+3
 ;ZP +0
 ;ZP :+2
 ;ZP X+9999
 ;ZP NOPE
 ;ZP X:NOPE
 ;ZP X^zprint1
 ;ZP X^zprint1:Y
 ;ZP X^zprint1:Y^zprint1
 ;ZP ^zprint1:+2
 ;ZP X,Y
 ;ZP -1
 ;ZP +-1
 ;ZP X:-1
 ;S A="X",B=1 ZP @A+B:@A+B
 ;S A="X:X+1" ZP @A
 ;ZP X+2:X
 Q
X W "x" ; tab
	W "tabbed"
	. W "dots"
 Q
Y	W "y"
