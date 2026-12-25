early3 ;
 F I=1:1:30 W !,I,": " D ONE
 W ! Q
ONE K (I),^H N $ET S $ET="G ERR" S X=1,E="",^H(1)=5 D @("C"_I) W " | ",$R Q
ERR W " ",$P($P($ZS,",",3),"-",3)," ",$R S $EC="" Q
F(V) W "f" Q V
C1 W X_^H(E) Q
C2 W X_^H($G(C)) Q
C3 W X_^H($G(C),1) Q
C4 W (X!X)_^H($G(C)) Q
C5 W X!X_(^H($G(C),.5,3)-1) Q
C6 W X!X_^H($G(C)) Q
C7 W X!X_^H(E) Q
C8 W $G(^H(1))_^H(E) Q
C9 W $G(^H(1))!X_^H(E) Q
C10 W $G(^H(1))!X_(^H(E)-1) Q
C11 W X_(^H(E)-1) Q
C12 W X_Z Q
C13 W X!X_Z Q
C14 W X!X_(Z-1) Q
C15 W X!X_(1/0) Q
C16 W X_(X/(X-1)) Q
C17 W X!X_(X/(X-1)) Q
C18 W X!X_$$F(2)_^H(E) Q
C19 W X_$$F(2)_^H(E) Q
C20 W X_(X!^H(E)) Q
C21 W X!X_(X!^H(E)) Q
C22 W X,X!X_^H(E) Q
C23 W X_X_X!X_^H(E) Q
C24 W $G(^H(1))_X!X_^H(E) Q
C25 W $G(^H(1))_$G(^H(E)) Q
C26 W X!X_$G(^H(E)) Q
C27 W X!X_$D(^H($G(C),2)) Q
C28 W X!X_$S(X:^H(E),1:0) Q
C29 W X!X_$E(^H(E),2) Q
C30 W 'X_^H(E) Q
