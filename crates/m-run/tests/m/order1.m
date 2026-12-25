order1 ;when operands are read
 S A=1 W A+$I(A),! S A=1 W A_$I(A)_A,! S A(1)=1 W A(1)+$$S(.A),! S A=1,A(1)=1 W A(1)_$$S1()_A(1),!
 S A=1 W $$F(A,$$S(.A)),! S A=1 W $$F(A,$I(A),A),!
 S A="a,b,c",N=1 W $P(A,",",$$SN()),! S A="a,b,c" W $P(A,",",$$SA()),!
 S A=1 W (A+0)+$$S(.A),! S A=1 W -A+$$S(.A),! S A=1 W A*2+$$S(.A)+A,!
 S A=1 W A=$$S(.A),! S A=1 W A&$$S0(),! S ^A=1 W ^A+$$SG(),! S A=1 S B=A+$$S(.A) W B,!
 S A=1 W $S(A:A,1:0)+$$S(.A),! S A=1 W $G(A)+$$S(.A),! S A=1 W A_(A_$$S(.A)),!
 S A=1,X="A" W @X+$$S(.A),! S A=1 W $L(A_$$S(.A)),!
 N $ET S $ET="W ""E "",! S $EC=""""" D KK
 S A=1 S X(A,$$S(.A))=1 ZWR X
 K X S A=1 S X(A)=$$S(.A) ZWR X K X S A=1,X(1)="one",X(11)="el" W X(A)_$$S(.A),!
 S A=1 W A,$$S(.A),A,!
 S A=1 W A>$$S(.A),! S A="x" W A]$$S(.A),! S A=1 W A?1N&$$S(.A),!
 S A=5 W $E("abcdefghijklmnopqr",A,$$S(.A)),!
 S A=1,B=2 W A+B+$$S(.A)+$$SB(),!
 Q
S(Z) S Z=Z+10 Q Z
S1() S A(1)=A(1)+10 Q A(1)
SN() S N=3 Q N
SA() S A="x,y,z" Q 2
S0() S A=0 Q 1
SB() S B=100 Q 1000
SG() S ^A=^A+10 Q ^A
KK S A=1 W A+$$K(),! Q
K() K A Q 5
F(X,Y,Z) Q X_"/"_Y_"/"_$G(Z)
