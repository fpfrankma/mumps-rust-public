exp1 ;order of evaluation around functions with side effects
 F X="A_$$S","A_$$S_A","A_$$T(.A)_A","A_($$S)","(A_$$S)_A","A_(A_$$S)","A_$$S_A_$$S_A","$$S_A","A_$L($$S)_A","A_(1+$$S)_A","$P(A_$$S,1)_A","A_$S($$S:A,1:0)","+A_$$S","A(1)_$$S","A_A(1)_$$S_A","A_""x""_$$S","A+0_$$S" D
 . S A=1,A(1)=5 X "S Y="_X W X,"=",Y,"  "
 W !
 F X="A+$$S","A+$$S+A","A+$$T(.A)+A","A+A+$$S","(A+$$S)+A","A+(A+$$S)","A+(1+$$S)","A+(1+$$S)+A","A=$$S","A*2+$$S","A+($$S_1)","A_1+$$S","-A+$$S","A(1)+$$S","A&$$S+A","A+$L($$S)","A+$L($$S)+A" D
 . S A=1,A(1)=5 X "S Y="_X W X,"=",Y,"  "
 W !
 F X="$E(A,1,$$S)","$P(A,1,$$S)","$F(A,$$S)","$L(A,$$S)","$TR(A,1,$$S)","$J(A,$$S#50)","$G(A(1),$$S)","$S(1:A_$$S)","$$V(A,$$S,A)","$$V(A(1),$$S,A)","$$V(A+0,$$S,A)" D
 . S A=1,A(1)=5 X "S Y="_X W X,"=",Y,"  "
 W ! Q
S() S A=A+10,A(1)=7 Q 100
T(A) S A=A+10 Q 100
V(X,Y,Z) Q X_","_Y_","_Z
