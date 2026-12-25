for3 ;
 F I=1:2:6 W I," "
 W I,! F I=5:-2:0 W I," "
 W I,! F I=1:1:0 W "no"
 W I,! F I=1,"a",3:1:5,-1:-1:-3 W I," "
 W I,! F I=1:0:5 S I=I+2 W I," " Q:I>8
 W I,! F I=.1:.1:.5 W I," "
 W I,! S N=3 F I=1:1:N S N=5 W I," "
 W I,! S S=1 F I=1:S:9 S S=3 W I," "
 W I,! F I="2x":"1y":"4z" W I," "
 W I,! F I=1:1:3 F J=1:1:3 Q:J=2  W I,J," "
 W I,J,! F I=1:1 Q:I>3  W I
 W I,! S I=0 F  S I=I+1 Q:I=4  W I
 W I,! F I=1:1:3 S I="x" W I Q
 W I,! F I=1:1:3 D  W "b"
 . Q:I=2  W I
 W ! F I=1:1:3 D Q W I
 W ! F I=1:1:3 X "Q:I=2  W I"
 W ! F A(1)=1:1:2 W A(1)
 W ! F ^G(1)=1:1:2 W ^G(1),$R
 W ! F I=1:1:3 I I=2 W "two" Q
 W I,! F I=1:1:2,I:1:4 W I," "
 W !
 Q
Q Q
