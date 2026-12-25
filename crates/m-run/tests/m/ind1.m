ind1 ;indirection of names and arguments
 S A=1,B="A",C="B" W @B,@@C,!
 S A(1)=5,A(1,2)=6,B="A(1)" W @B,@B@(2),!
 S B="A" W @B@(1),@B@(1,2),!
 S ^G(1)=7,^G(1,2)=8,B="^G" W @B@(1),! S B="^G(1)" W @B,@B@(2),!
 S X="A(1):1,""x""" W @"A(1),""y""",!
 S X="A+4" W @X,! S X="(A+4)*2" W @X,!
 S X="$L(""abc"")" W @X,! S X="""lit""" W @X,!
 S X="5" W @X,! S X="-A" W @X,!
 S X="A(1)" W $D(@X),$G(@X),$O(@X@("")),$NA(@X),!
 S X="A" W $O(@X@(1)),"/",$Q(@X),!
 S X="1?1N" I @X W "pat",!
 S X="1N",Y="1""a""" W 5?@X,"a"?@Y,"b"?@Y,!
 S X="WR^ind1(3)" D @X S X="WR(4)" D @X S X="WR" D @X@(5)
 S X="WR(6),WR(7)" D @X W !
 S L="WR" D @L^ind1(8) S R="ind1" D @L^@R W !
 W $$@L^ind1(3),!
 S X="W ""xx""" X X W !
 S X="X" W $L(@X),!
 S X="A",Y="B" S @X=5,@Y="q" W A,B,!
 S X="" S Y=$S(X="":0,1:@X) W Y,!
 W $T(@L),$T(@L^@R),$T(+1^@R),!
 S X="Y,Z" N @X S Y=1 W $D(Y),!
 S X="!,""a"",?10,""b"",!" W @X
 S A="@B",B="C",C="deep" W @A,!
 Q
WR(X) W $G(X,"u")," " Q:$Q "r" Q
