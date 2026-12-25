for4 ;
 S $ET="W $P($ZS,"","",3),! S $EC="""""
 D A,B,C,D,E,F,G,H
 Q
A F I=1:1:3 K I W "a"
 Q
B F I=1:U:3 W "b"
 Q
C F I=1:1:U W "c"
 Q
D F I=1:1:3 N I W "d"
 Q
E F I=1:1:5 G E1:I=3 W I
 Q
E1 W " out ",I,! Q
F F I=1:1:3 F J=1:1:3 G F1:J=2 W I,J," "
 Q
F1 W "out ",I,J,! Q:I=3  Q
G F I=1:1:3 D G1(.I) W I," "
 W ! Q
G1(X) S X=X+1 Q
H F I=1:1:2 D
 . F I=5:1:6 W I," "
 W I,! Q
