indfor1 N $ET S $ET="W $P($P($P($ZS,"","",3,4),""-"",3),"" because""),! S $EC=""""" 
 N Z F Z=1:1:18 W Z,": " D @("L"_Z) W !
 Q
L1 S X="I" F @X=1:1:3 W I," " S:I=2 X="J"
 W "I=",$G(I)," J=",$G(J) Q
L2 S X="A(K)",K=1 F @X=1:1:3 S K=K+1 W K," " Q:K>5
 ZWR A Q
L3 K A S K=1 F A(K)=1:1:3 S K=K+1 W K," " Q:K>5
 ZWR A Q
L4 S X="I" F @X=1,5,"a" W I," " S:I=1 X="J"
 W $G(J) Q
L5 S X="I" F @X=1:1:2,7:1:8 W I," " S:I=2 X="J"
 W $G(J) Q
L6 S X="^G(1)" F @X=1:1:3 W ^G(1)," "
 Q
L7 S X="" F @X=1:1:3 W 1
 Q
L8 S X="A B" F @X=1:1:3 W 1
 Q
L9 S X="@Y",Y="I" F @X=1:1:3 W I," "
 Q
L10 S X="B" F @X@(1)=1:1:3 W B(1)," "
 Q
L11 S X="I" F @X=$$S():1:3 W I," ",$G(J)," "
 Q
L12 S X="I" F @X=1:1 W I," " K I Q
 Q
L13 F @UND=1/0:1:3 W 1
 Q
L14 S X="A(UND)" F @X=1/0:1:3 W 1
 Q
L15 S X="V",V=1 D P(.@X) W V S X="W" D P(.@X) W W Q
L16 S X="V(1)" D P(.@X) Q
L17 S X="V",V=1 D P2(.@X,$$S2()) W V," ",$G(U) S X="@Y",Y="V" D P(.@X) W " ",V Q
L18 S X="^G" D P(.@X) Q
S() S X="J" Q 1
S2() S X="U" Q 1
P(A) S A=$G(A)+10 Q
P2(A,B) S A=$G(A)+10 Q
