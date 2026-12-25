gapwrite1 ;
 S X="abc",Z=0
 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W L," => " D E W !
 Q
E N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because"") S $EC=""""" 
 N I X L
 Q
D ;
 ;W (1)_(1/Z)
 ;W (X)_(1/Z)
 ;W ($L(X))_(1/Z)
 ;W ("a"_X)_(1/Z)
 ;W (X!1)_X_(1/Z)
 Q
