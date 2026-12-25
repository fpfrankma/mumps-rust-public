append1 ;
 F I=1:1:36 K (I) W !,I,": " D ONE
 W ! Q
ONE N $ET S $ET="G ERR" S X="x",A(1)="a",A(1,2)="b",I2=1,L=$J("",300) D @("C"_I) Q
ERR W " ",$P($P($ZS,",",3),"-",3)," ",$P($ZS,",",4)," X=",$E($G(X),1,50)," A=",$G(A(1)) S $EC="" Q
SH W " X=",$TR($E(X,1,20)," ","."),"/",$L(X)," A=",$TR($E($G(A(1)),1,20)," ","."),"/",$L($G(A(1)))," A2=",$G(A(1,2)) Q
C1 S X=X_"y" D SH Q
C2 S X=X_X D SH Q
C3 S X=L,X=X_X_X D SH Q
C4 S X=X_U D SH Q
C5 S U=U_"a" Q
C6 S U=U_V Q
C7 S U=U_(1/0) Q
C8 S A(I2)=A(I2)_"z" D SH Q
C9 S A(I2,2)=A(I2,2)_"z"_X D SH Q
C10 S A(9)=A(9)_"z" Q
C11 S A(V)=A(V)_"z" Q
C12 S X=X_$$F(1) D SH Q
C13 S X=X_$$K()_"q" D SH Q
C14 S U=U_$$M() W U Q
C15 S A(I2)=A(I2)_$$I() D SH W I2 Q
C16 Q
C17 S X=L,Y=X,X=X_"end" D SH W " Y=",$L(Y) Q
C18 S X=L_"",Y=X F J=1:1:5 S X=X_J,Y(J)=X
 W $L(X) F J=1:1:5 W " ",$L(Y(J)),$E(Y(J),300,310)
 Q
C19 S X=L F J=1:1:400 S X=X_$C(J#26+65) I J#100=0 S Z(X)=J
 W $L(X)," ",$O(Z(""))=($E(X,1,$L($O(Z(""))))) W " ",$E(X,690,710) Q
C20 S X=L_"12",X=X_"3" W X+1," ",X=L Q
C21 S X=12 S X=X_3 W X+1," ",X=123," ",$D(A(X)) S A(X)="k" W A(123) Q
C22 S X=$J("",1048570) F J=1:1:10 S X=X_"abc"
 Q
C23 S X=L,$E(X,5)="Q" D SH W $F(X,"Q") Q
C24 S X=L,Y=X,$E(X,301)="Q" W $L(X),$L(Y) S $E(X,305,306)="RS" W $L(X),$TR($E(X,299,310)," ",".") Q
C25 S X=L,$E(X,2,299)="" W $L(X) S X=L,$E(X,2,1)="s" W $L(X) S $E(X,0)="s" W $L(X) S $E(X,-5,2)="abc" W $L(X),$E(X,1,3) Q
C26 S X=L,$E(X,3)=X W $L(X) S $E(X,3)=X W $L(X) Q
C27 S X=L,$E(X,2000000)="a" Q
C28 S X=$J("",1048576),$E(X,1)="ab" Q
C29 TS ():SERIAL  S X=L S:$TR<1 X=X_"a" S X=X_"b" W $L(X) TRE:$TR<2  TC  D SH Q
C30 S X=L D S30(.X,X) W $L(X) Q
S30(P,V) S P=P_"1",X=X_"2",V=V_"3" W $L(P)," ",$L(V)," " Q
C31 S X=L_"a" N X S X="n" S X=X_"b" W X Q
C32 S @"X=X_""i""" D SH Q
C33 S (X,Y)=X_"m" W X,Y S X=X_"n",Y=Y_"o" W X,Y Q
C34 S:1 X=X_"c" S X=X_(X!0) S X=X_$D(X)_$G(X) W X Q
C35 S X=X_^G(1) Q
C36 S X=L_"z",^G(1)=X,X=X_"y" W $L(^G(1)) S ^G(1)=^G(1)_"v" W $L(^G(1)) M B=A S B(1)=B(1)_"t" W A(1),B(1) K ^G Q
F(N) S X=X_"f" Q "F"
K() K X Q "k"
M() S U="m" Q "M"
I() S I2=2 Q "i"
KA() K A(1) Q "q"
