for1 ;
 F I=1:1:3 W I," "
 W I,!
 F I=5:-1:3 W I," "
 W I,!
 F I=1:1:0 W "no"
 W I,!
 F I=1,3,"a",5:1:7,.5:.25:1 W I," "
 W I,!
 F I=1:1 Q:I>4  W I," "
 W I,!
 F  Q:I<1  S I=I-1 W I
 W !
 F I=1:1:3 F J=1:1:3 Q:J=2  W I,J," "
 W !
 F I=1:1:3 S I=I+1 W I," "
 W I,!
 S A(1)=0 F A(1)=1:1:3 W A(1)
 W A(1),!
 S K=1 F X(K)=1:1:3 S K=2 W X(1)
 W !
 S E=3 F I=1:1:E S E=5 W I
 W !
 S S=1 F I=1:S:6 S S=2 W I
 W !
 F I="1x":"1y":"3z" W I," "
 W !
 F I="1x","2y" W I," "
 W !
 F I=1:0:3 S X=$G(X)+1 Q:X>3
 W X,!
 F I=1:1:2,I:1:4,I W I," "
 W !
 F I=1:1:3 I I=2 W "two",!
 E  W "else",!
 F I=1:1:3 W I Q:I=2  W "."
 W !
 F I=10:1:12 K I S I=11 W I Q:$G(C)>2  S C=$G(C)+1
 W !
 Q
