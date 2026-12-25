undsub1 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W L," => " D E W !
 Q
E N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because"") S $EC=""""" 
 N I,Y,X S E="",A=1,X(1)=1,X(2,3)=23 X L
 Q
D ;
 ;W $G(Y(U))
 ;W $G(Y(U,1/0))
 ;W $G(X(U))
 ;W $G(X(5,U))
 ;W $G(X(1,U))
 ;W $G(X(2,U))
 ;W $G(X(U,2))
 ;W $D(Y(U))
 ;W $D(X(1,U))
 ;W $D(X(2,U))
 ;W $D(X(5,U,7))
 ;W $O(Y(U))
 ;W $O(Y(U,1))
 ;W $O(X(1,U))
 ;W $O(X(5,U))
 ;W $O(X(5,U,1))
 ;W $O(X(2,U))
 ;W $Q(Y(U))
 ;W $Q(X(5,U))
 ;K Y(U)
 ;K X(5,U)
 ;ZK X(5,U)
 ;W Y(U)
 ;W X(5,U)
 ;W X(5,6)
 ;M Z=X(5,U)
 ;M X(5,U)=X(2)
 ;W $NA(X(5,U))
 ;W $I(X(5,U))
 ;S X(5,U)=1
 ;S $P(X(5,U),",")=1
 ;D P(X(5,U))
 ;S Z=X(5,U)+1
 ;W $G(X(5,U),7)
 ;S Y=1 W $G(Y(U))
 ;S Y=1 W $D(Y(U))
 ;S Y(1)=1 K Y(1) W $G(Y(U))
 ;W $G(@"X(5,U)")
 ;W $G(@"X"@(5,U))
 ;W $G(X(5,U(1)))
 ;W $G(X(5,U+1))
P(A) Q
