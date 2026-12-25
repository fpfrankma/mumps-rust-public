gapmisc1 ;
 K ^G S X="abc",^G(1)=1
 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W L," => " D E W !
 Q
E N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because"") S $EC=""""" 
 N I X L
 Q
D ;
 ;W $D(@"X"@(5,U))
 ;W $$F(1)+$D(^H(2,$$F(1),UND)),$R
 ;S ($P(X,U,0),A)=1
 ;W (1&1)+$$S(5)_$S(^G(1)=1:"old",1:"new")
 ;I 1&($$F("a")=1)&(X?@$$T("b"))
 ;W $$F("a")&$$F("b")_$$F("c",$S(1:$$F("d")))
 ;W "a"?1A.B
 Q
F(V,W) W V Q $G(W,1)
T(V) W V Q "1.E"
S(N) S ^G(1)=N W "s" Q 0
