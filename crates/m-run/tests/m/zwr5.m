zwr5 ;zwrite
 S A=1,A("x")="q""r",A(1,2)=$C(9)_"ab"_$C(0,1)_"z",A(-1.5)="",B=.5,B("a",1)="01",C="",AB=3
 ZWR  W "--",!
 ZWR A W "--",!
 ZWR A(1,*) W "--",!
 ZWR A(*) W "--",!
 ZWR A(1:"x") W "--",!
 ZWR A(:) W "--",!
 ZWR A(,2) W "--",!
 ZWR ?1"A".E W "--",!
 ZWR A(?1"x") W "--",!
 S ^G=1,^G(1)=2,^G(1,"b")=3 ZWR ^G W "--",! ZWR ^G(1,*) W "--",! ZWR ^(1) W $R,"--",!
 D X(.A) ZWR $ZV,$X
 S X="A(1,2)" ZWR @X S X="A" ZWR @X
 ZSHOW "V" W "--",!
 ZSHOW "V":Q W "--",! K A,B,AB,X ZWR Q K Q
 ZSHOW "S" D Y ZSHOW "I":Z K Z N V D EE
 L ^A(1),+B:1 ZA ^A(1) ZSHOW "L" L
 ZSHOW "D" 
 ZWR ZZ(1)
 Q
X(P) S P(9)=1 ZWR  Q
Y ZSHOW "S":^S ZWR ^S X "ZSHOW ""S""" Q
EE N $ET S $ET="W $P($ZS,"","",2,9),! S $EC=""""" ZWR ZZ
 Q
