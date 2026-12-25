for2 ;ugly corners of FOR
 N $ET S $ET="W ""ERR "",$P($ZS,"","",2,3),"" "",$P($ZS,"","",4,9),! S $EC="""""
 D A,B,C,D,E,F,G,H Q
A F I=1:1:3 K I
 W "no",! Q
B F I=1:1:UND W I
 Q
C S I=5 F I=I:I:20 W I," "
 W ! Q
D F I=1:1:3 D  W "x"
 . I I=2 S I=3
 W I,! Q
E F I=1E3:1E3:3E3 W I," "
 W ! F I=.1:.1:.5 W I," "
 W ! F I=-1:-.5:-3 W I," "
 W ! Q
F S V="I" F @V=1:1:3 W I
 W !
 S V="A(1)" F @V=1:1:3 W A(1)
 W ! Q
G F I=1:1:2,0:1:1 F J=I:1:2 W I,J," "
 W ! Q
H F I=999999999999999998:1:1000000000000000001 W I," " Q:$G(HH)>6  S HH=$G(HH)+1
 W ! Q
