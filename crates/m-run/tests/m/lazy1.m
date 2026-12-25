lazy1 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W L," => " D E W !
 Q
E N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because"") S $EC=""""" 
 N I,Y,X K ^G,A S E="",Z=0,X="abc" X L
 Q
D ;
 ;W $P(U,"",1)
 ;W $P(U," ",3,0)
 ;W $P(U," ",3,2)
 ;W $P(U," ",0)
 ;W $P(U," ",-1)
 ;W $P(U," ",0,1)
 ;W $P(U,"  ",3,2)
 ;W $P(U,E,1)
 ;W $P(U,E)
 ;W $P(U,V)
 ;W $P(X,V)
 ;W $P(X,V,0)
 ;W $P(X,V,3,2)
 ;W $P(U(1)," ",3,2)
 ;W $P(U,V,3,2)
 ;W $P(U,"",3,2)
 ;W $P(@"U"," ",3,2)
 ;W $E(U,3,2)
 ;W $E(U,0)
 ;W $E(U,-1)
 ;W $E(U,0,0)
 ;W $E(U,2,1)
 ;W $A(U,0)
 ;W $A(U,-1)
 ;W $A(U)
 ;W $L(U,"")
 ;W $L(U,E)
 ;W $L(X,V)
 ;W $L(U,V)
 ;W $F(U,"")
 ;W $F(U,E)
 ;W $F(X,V)
 ;W $F(U,V)
 ;W $F(U,"",3)
 ;W $F(U,"a",3)
 ;W $TR(U)
 ;W $TR(U,"")
 ;W $TR(U,"a")
 ;W $TR(U,E)
 ;W $TR(E,U)
 ;W $TR(E,"a",U)
 ;W $TR(X,"",U)
 ;W $TR(X,"a",U)
 ;W $TR(X,U,V)
 ;W $J(U,0)
 ;W $J(U,V)
 ;W $J(U,3,2)
 ;W $J(U,3,-1)
 ;W $J(1,3,-1)
 ;W $FN(U,"")
 ;W $FN(U,"Q")
 ;W $FN(1,V)
 ;W $FN(U,V)
 ;W $FN(U,"P",-1)
 ;W $RE(U)
 ;W $QS(U,1)
 ;W $QL(U)
 ;W $QS("A(1)",V)
 ;W $C(U)
 ;W $ZP(U," ",3,2)
 ;W $ZE(U,3,2)
 ;W $ZL(U)
 ;W $ZPIECE(U,"",1)
 ;W $ZCO(U,"U")
 ;W $ZD(U,V)
 ;S $P(X,U,3,2)=1
 ;S $P(X,"",1)=1 W X
 ;S $P(X,"",3,2)=1 W X
 ;S $P(X,E)=1/0 W X
 ;S $P(X,U,0)=1
 ;S $P(X,U,0)=V
 ;S $P(X,"",1)=V
 ;S $P(NEW,"",2)="a" ZWR NEW
 ;S $P(NEW,"")="a" ZWR NEW
 ;S $P(^G,"")="a" ZWR ^G
 ;S $P(^G(U),",",3,2)="a"
 ;S $P(X(U),",",3,2)="a"
 ;S $E(X(U),3,2)="a"
 ;S $E(X(U(1)),3,2)="a"
 ;S $P(^(1),",",3,2)="a"
 ;S $P(X,",",U,2)="a"
