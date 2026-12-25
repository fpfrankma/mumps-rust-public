ind3 ;argument indirection in every command
 S X="A=1,B=2" S @X W A,B S X="(C,D)=3" S @X W C,D S X="A,B" K @X W $D(A),$D(B)
 S X="A",Y="E=5" S @X=7,@Y,F=6 W A,E,F,! S X="A,C" D S W A,C,!
 S X="W1,W1^ind3,W2(3)" D @X S X="""W 1""",Y="""W 2""" X @X,@Y S X="X,Y" S X1="W 4",Y1="W 5",X="X1,Y1" X @X W !
 S X="""a"",!,?5,""b"",*67" W @X,1 S X="1:2" W ! S X="A=7,C=3" I @X W "yes"
 S X="A=7,C=4" I @X W "no"
 E  W " else",!
 S X="G1:0,G2" G @X
G1 W "no"
G2 W "g2 " S X="^A(1)=2,^B=3" S @X S X="^C=^A,^C(9)=^B" M @X ZWR ^C S X="^A,^B" K @X W $D(^A),$D(^B),!
 S X="A:0,C" D:0 @X S X="(A,X)" K @X W $D(A),$D(C),! S X="0" H @X S X="N",N=0 Q:@X  W "end",! Q
S N @X W $D(A),$D(C) S A=9 Q
W1 W "w1 " Q
W2(X) W "w2",X," " Q
