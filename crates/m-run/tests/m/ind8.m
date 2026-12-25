ind8 ;
 S A=1,B="A",C="B",D="A(1)",A(1)="x",A(1,2)="y",E="A(1,2)" W @B,@@C,@D,@E,@D@(2),@B@(1),@B@(1,2),!
 S @B=5,@D@(3)="new",@"A(4)"=4 ZWR A S F="A=7,G=8" S @F W A,G,! S F="A(5)=5" S @F,A(6)=6 ZWR A
 S F="A,G" K @F W $D(A),$D(G),! S F="X=1 W ""no""" S $ET="W $P($ZS,"","",3),! S $EC=""""" D T(F) D T("1") D T("X=") D T("X=1,") D T(" X=1")
 S F="""a"",!,""b"",?5,*65" W @F,! S F="1" I @F W "yes" S F="0,1/0" I @F W "no"
 W $T,! S F="L1:0,L2" D @F S F="L1:1" D @F W ! S P="1N",V="5" W V?@P,! S Q="V" W @Q=5
 Q
T(F) S @F W "ok",! Q
L1 W "L1" Q
L2 W "L2" Q
