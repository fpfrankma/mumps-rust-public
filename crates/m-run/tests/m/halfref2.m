halfref2 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W L," => " D E W !
 Q
E N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because""),"" R="",$R S $EC=""""" 
 N I,Y,X K ^G,A S E="",Z=0,^G=0,X="abc",^X(8,9)=1,Z1="1,2" X L W " R=",$R," N=",$NA(^(7))
 Q
F(V) W "f" Q 1
D ;
 ;W $G(^H(2,UND),5)
 ;W $Q(^H(2,UND),1)
 ;W $Q(^H(2,UND),-1)
 ;W $O(^H(2,UND),1)
 ;S Y=1 W $O(^H(2,UND),Y)
 ;W $O(^H(2,3),UND)
 ;W $O(^H(2,3),1/0)
 ;W $I(^H(2,UND),1)
 ;W $I(^H(2,3),UND)
 ;W $G(^H(2,3),UND)
 ;S $P(^H(2,3),"^")=UND
 ;S $P(^H(2,3),UND)=1
 ;S $P(^H(2,3),"^",UND)=1
 ;S $E(^H(2,3),1)=UND
 ;S $E(^H(2,3),0)=UND
 ;S (^H(2,3))=UND
 ;S ^H(2,3)=A(1)
 ;S ^H(2,3)=UND(1)
 ;S ^H(2,3)=^NO
 ;S @"^H(2,3)"=UND
 ;S @"^H(2,3)=UND"
 ;S ^(5)=UND
 ;S ^H(2,E)=UND
 ;S ^H(E,2)=UND
 ;S ^H(2,E,3)=UND
 ;S ^H(UND)=UND2
 ;M X=^H(2,UND) 
 ;ZK ^H(2,UND)
 ;W ^H($G(^X(8,9)),UND)
 ;D F(^H(2,UND))
 ;W $$F(^H(2,UND))
 ;W $D(^H(2,3)),$D(^(4,UND))
 ;I ^H(2,UND)
 ;W ^H(2,UND,3)_X
 ;W X_^H(2,UND)
 ;W ^X(8,9)_^H(2,UND)
 ;W ^H(2,UND)_^X(8,9)
 ;W ^H(2,UND)+(1/0)
 ;W ^H(2,3)+(1/0)
 ;W ^H(UND)+^H(4)
 ;K ^H(2,UND),^H(7)
 ;ZWR ^H(2,UND)
 ;W $T(+UND)
 ;S (^(1),^H(2,3))=UND
 ;S (^H(2,3),^(1))=UND
 ;S (X,Y)=UND
 ;S ^G(UND)=1,^H(3)=1
 ;S:^H(2,UND) X=1
 ;H ^H(2,UND)
 ;F I=^H(2,UND):1:3 W 1
 ;W ?^H(2,UND)
 ;W *^H(2,UND)
