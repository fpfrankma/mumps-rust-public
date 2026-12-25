halfref1 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W L," => " D E W !
 Q
E N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because""),"" R="",$R S $EC=""""" 
 N I,Y,X K ^G,A S E="",Z=0,^G=0,X="abc",^X(8,9)=1 X L W " R=",$R," N=",$NA(^(7))
 Q
D ;
 ;W ^G(UND)
 ;W ^G(2,UND)
 ;W ^G(2,3,UND)
 ;W ^G(2,UND,4)
 ;W ^G(2,UND(1))
 ;W ^G(2,UND+1)
 ;W ^G(2,1/0)
 ;W ^H(UND)
 ;W ^H(2,UND)
 ;W ^(UND)
 ;W ^(2,UND)
 ;W $G(^G(2,UND))
 ;W $D(^H(2,UND))
 ;W $O(^H(2,UND))
 ;W $O(^H(2,UND),-1)
 ;W $Q(^H(2,UND))
 ;W $NA(^H(2,UND))
 ;W $NA(^H(2,3))
 ;W $NA(^(2,3))
 ;W $NA(^(2,UND))
 ;W $NA(^H(2,E))
 ;W $QS($NA(^H(-1,.5)),2)
 ;W $I(^H(2,UND))
 ;S ^H(2,UND)=1
 ;S ^H(UND)=1
 ;S ^H(2,3)=UND
 ;S ^H(2,3)=UND+1
 ;S (^H(2,UND),A)=1
 ;S (A,^H(2,UND))=1
 ;S (^H(1),^H(2,UND))=1
 ;S $P(^H(2,UND),"^")=1
 ;K ^H(2,UND)
 ;M ^H(2,UND)=X
 ;M X=^H(2,UND)
 ;M ^H(2,UND)=^G
 ;M ^H(2,3)=^G(1,UND)
 ;L ^H(2,UND)
 ;L ^H(2,3)
 ;W $G(@"^H(2,UND)")
 ;W $G(@"^H"@(2,UND))
 ;W ^H(UND,2)
 ;W ^H(2,UND,1/0)
 ;W ^H(2,E,UND)
 ;W ^H(UND,E)
 ;W ^H(E,UND)
 ;W $G(^H(2,$G(^H(5,6)),UND))
 ;W $S(^H(2,UND):1,1:2)
 ;S A(^H(2,UND))=1
 ;W 0&^H(2,UND)
 ;W ^H(2,$G(UND))
 ;W ^H(2,$C(-1),UND)
 ;W ^X(8,UND)
