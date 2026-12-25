ind2 ;more indirection
 N $ET S $ET="W ""ERR "",$P($ZS,"","",2,3),"" "",$P($ZS,"","",4,9),! S $EC="""""
 D A,B,C,D,E,F,G,H,I,J,K Q
A S X="" W @X,! Q
B S X="1A" W @X,! Q
C S X="A B" S A=1 W @X,! Q
D K UND W @UND Q
E S X="UND" W @X Q
F S X="A(" S @X=1 Q
G S X="A=" S @X Q
H S X="@X" W @X Q
I S X="W 1+" X X W "no" Q
J S X="W 1 ZZBAD 5" X X W "no",! Q
K S X="A(1,2)" S @X@(3)=1 ZWR A S X="A()" S @X@(1)=2 Q
