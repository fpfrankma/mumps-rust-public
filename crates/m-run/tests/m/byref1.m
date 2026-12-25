byref1 ;
 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W L," => " D E W !
 Q
E N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because"") S $EC=""""" 
 N I X L
 Q
D ;
 ;S X="A",A=1 D S(.@X) W A
 ;S X="A(1)" D S(.@X)
 ;S X="A" D S(.@X@(1))
 ;S X="^A" D S(.@X)
 ;S X="A+1" D S(.@X)
 ;S X="NEW" D S(.@X) W NEW
 ;S X="@Y",Y="Z" D S(.@X) W Z
 ;D S(.@UND)
 ;S X="A" W $$S(.@X),A
 Q
S(P) S P=5 Q:$Q P Q
