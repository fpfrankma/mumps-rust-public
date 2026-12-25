namez1 ;
 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W L," => " D E W !
 Q
E N $ET S $ET="W $P($ZS,"","",3,4) S $EC=""""" 
 X L Q
D ;
 ;W $NA(A,-1)
 ;W $NA(A(1),-2)
 ;W $NA(^A(1/0),-2)
 ;W $NA(A(1),"x")
 ;W $NA(A(1),1/0)
 ;W $NA(A(U),-1)
 ;W $ZCO("a","UTF-8","M")
 ;W $ZCO("a","M","UTF-8")
 ;W $ZCO("a","UTF-8","UTF-16")
 ;W $ZCO("a","DEC","OCT")
 ;W $ZCO("a","X","Y")
 ;W $ZCO("a","HEX","HEX")
 ;W $ZCO("a","DEC","DEC")
 ;W $ZCO("ff","hex","dec")
 ;W $ZCO("a","UTF-8","UTF-8")
 ;W $ZCO("abc","U",1)
