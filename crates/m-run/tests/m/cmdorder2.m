cmdorder2 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W L," => " D E W !
 Q
E N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because"") S $EC=""""" 
 N I K ^G,X,Y S A=1,D="1",X(1)="one",X(2)="two" X L
 Q
F() S A=A+1,D=D+1,Z="z" Q 1
D ;
 ;S X(U1)=1/0
 ;S X(U1)=U2
 ;S X(U1)=$$F
 ;S ^G(U1)=1/0
 ;S ^G(U1)=U2
 ;S ^G(U1)=$$F W D
 ;S ^G=1,^(U1)=1/0
 ;S (X(U1),Y)=1/0
 ;S (X(U1),Y(U2))=U3
 ;S $P(X(U1),",",U2)=1/0
 ;S $P(X(1),U1,U2)=1/0
 ;S $P(X(1),U1)=1/0
 ;S $P(X(U1),",")=1/0
 ;S $E(X(1),U1)=1/0
 ;S $P(^G(U1),",")=1/0
 ;S $P(^G(1),",",U1)=U2
 ;S X(Y(1))=1/0
 ;S X(Y(1),U1)=1/0
 ;S X(U1,Y(1))=1/0
 ;S X(D)=$$F ZWR X
 ;S X(D,$$F)=D ZWR X
 ;S $P(X(D),",",D)=$$F ZWR X
 ;S ^G(D)=$$F ZWR ^G
 ;S ^G(1)=0,^(D)=$$F ZWR ^G
 ;S (X(D),Y(D))=$$F ZWR X,Y
 ;S X(1/0)=1/0
 ;W $G(X(D),$$F)
 ;W $D(X(U1,$$F)),D
 ;W $G(^G(U1),1/0)
 ;W $D(^(U1))
 ;W $O(^G(U1,1/0))
 ;K X(U1,1/0)
 ;M X(U1)=^G(1/0)
 ;M X(U1)=^G(U2)
 ;M X(1/0)=^G(U2)
 ;S A=^G(U1,U2)
 ;F I=U1:1/0:1 W 1
 ;F I=U1:U2:U3 W 1
 ;F X(U1)=1:1:1/0 W 1
 ;D G(U1,1/0)
 ;D G(U1,$$F) W D
 ;W ?U1,1/0
 ;W U1,1/0
 ;I U1,1/0
 ;L ^G(U1,1/0)
 ;L (^G(U1),^G(1/0))
 ;S @"X(U1)"=1/0
 ;S @"X"@(U1)=1/0
 ;W @"X"@(U1,1/0)
 ;W @"X"@(D,$$F)
 ;W X(U1)+(1/0)
 ;W X(U1)_^G(1)
 ;W -U1+(1/0)
 ;W 'U1+(1/0)
 ;W $L(U1)+(1/0)
 ;W (U1+1)+(1/0)
 ;W U1?1N+(1/0)
 ;W 1+U1+(1/0)
 ;W U1_1_(1/0)
 ;S Z=U1_1_(1/0)
 ;S Z=1_U1_U2_(1/0)
 ;S Z=(1_U1)_(1/0)
 ;S Z=U1&(1/0)
 ;W $S(1:U1,1:1/0)
 ;Q:U1+(1/0)
G(A,B) W A,B Q
