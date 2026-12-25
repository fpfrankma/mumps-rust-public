sel2 ;
 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W L," => " D E W !
 Q
E N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because"") S $EC=""""" 
 N I X L
 Q
D ;
 ;W $S(0:1,1:2)
 ;W $S(0:1/0,1:2)
 ;W $S(1:1,1/0:2)
 ;W $S(0:1)
 ;W $S("":1,"a":2,"1a":3)
 ;W $S($$T(0):"a",$$T(1):"b",$$T(1):"c")
 ;W $S(1:$S(0:1,1:$S(1:5)))+1
 ;W $S(UND:1,1:2)
 ;S X=$S(1:"x",1:UND) W X
 Q
T(V) W "t" Q V
