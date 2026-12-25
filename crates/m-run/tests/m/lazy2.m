lazy2 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W L," => " D E W !
 Q
E N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because"") S $EC=""""" 
 N I,Y,X K ^G,A S E="",Z=0,X="abc" X L
 Q
D ;
 ;W $P(U," ",0,0)
 ;W $P(U," ",-1,-1)
 ;W $P(U," ",-3,0)
 ;W $P(U,"ab",0)
 ;W $P(U,E,0)
 ;W $P(U,"",0)
 ;W $P(X,U,0,0)
 ;W $P(U," ",V,0)
 ;W $P(U," ",3,V)
 ;W $P(U," ",3,1/0)
 ;S $P(X,U,-1)=1
 ;S $P(X,U,0,1)=1
 ;S $P(X," ",V,0)=1
 ;S $E(X,V,0)=1
 ;S $E(X(U),0)=1
 ;S $E(X(U),0)=1/0
 ;S ($E(X(U),0),A)=1
 ;S ($P(X,",",0),A)=V
 ;S ^G(1)=1,$P(^(1),U,0)=^G(1)
