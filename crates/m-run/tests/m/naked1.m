naked1 ;the naked indicator
 K ^A,^B,^C
 S ^A(1)=1,^A(1,2)=12,^A(1,3)=13,^A(3)=3,^B(1)=2,^B(1,3)=23,^C(9,1)=91
 S X=^A(1) W ^(3),$R,!
 S X=^A(1,2) W ^(3) W ^(3),$R,!
 S X=^A(1,2) S ^(5)=^C(9,1) W $R,! ZWR ^A,^C
 S X=^A(1,2) S ^(5,6)=^(3) W $R,!
 S X=^A(1,2) S ^(7,^B(1))=5 W $R,!
 S X=^A(1,2) S ^B(^(3))=6 W $R,!
 S X=^A(1,2) S $P(^(8),"^",2)=^B(1,3) W $R,!
 S X=^A(1,2) S (^(9),^A(4),^(5))=^(3) W $R,!
 S X=^A(1,2) W $D(^(3)) W $O(^(3)) W $G(^(99),"g") W $R,!
 S X=^A(1) W $NA(^B(1,2)) W $R,!
 S X=^A(1) W $O(^B),$R,!
 S X=^A(1) W $Q(^B(1)),$R,!
 S X=^A(1) K ^B(1,3) W $R,!
 S X=^A(1) L +^B(5) W $R L -^B(5) W $R,!
 S X=^A(1) S Y="^B(1)",Z=@Y W $R,! S Y="^(1)" W @Y,$R,!
 S X=^A(1),Y="^B" W @Y@(1) W $R,!
 S X=^A(1) W $S(0:^B(1),1:^C(9,1)) W $R,!
 S X=^A(1) I 0,^B(1)
 W $R,!
 S X=^A(1) W 0&^B(1) W $R,! W 1!^B(1),$R,!
 S X=^A(1) M D=^B W $R,! M ^D(1,2)=^A W $R,! M ^D(3)=D W $R,!
 S X=^A(1) W $I(^C(9,1)),$R,!
 S X=^A(1) W $D(^A) W $R,! ZWR ^A W $R,!
 S X=^A(1) W $T(+1^naked1) W $R,!
 S X=^A(1) K ^A W $R,!
 N $ET S $ET="W ""ERR "",$P($ZS,"","",2,3),"" "",$P($ZS,"","",4,9),! S $EC="""""
 D N1,N2,N3 Q
N1 S X=$D(^A) W ^(1) Q
N2 S X=^A(1,2) Q
N3 W $R,! W ^(3) Q
