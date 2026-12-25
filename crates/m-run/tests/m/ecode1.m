ecode1 ;setting $ECODE, codes of errors
 N $ET S $ET="W $EC,""|"",$ZS,! S $EC="""""
 D A,B,C,D,E,F,G,H,I,J,K,L,M,N,O,P,Q,R,S,T,U,V,W Q
A S $EC=",U1,U2," Q
B S $EC=",M6," Q
C S $EC=",Z150373850," Q
D S $EC="" W "ok",! Q
E S $EC=",U1" Q
F S $EC="M6" Q
G S X=1/0 Q
H S X=^UND(1,"a") Q
I S X=A(1,"b") Q
J S X=$P Q
K S X=$C(1,2 Q
L S X=^(1) Q
M W $S(0:1) Q
N S X="a" S X=$$@X Q
O S X=$O(X(1,"")) S X(1)=2 S X($J("",300))=1 S X="ok" W X,! Q
P W 1E50 Q
Q W 1E30*1E30 Q
R W 2**.5,! W -1**.5 Q
S H -1 W "ok",! Q
T W $J(1,2,-1) Q
U W $FN(1,"PT") Q
V W 5#0 Q
W S X="" S $ET="W $P($ZS,"","",1,3),! S $EC=""""" S ^G(X)=1 Q
