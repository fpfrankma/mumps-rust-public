incr2 ;
 W $I(A),$I(A),$I(A,5),$I(A,-.5),$I(A,"2x"),$I(A("x")),! S B="3abc" W $I(B),B,! S C="" W $I(C),!
 K ^G W $I(^G),$I(^G(1),2),$I(^(1)),$R,$I(^(3,4),0),$R,! S ^G="x" W $I(^G),! W $I(@"A"),$I(@"^G"@(1),10),!
 S X=5,X=X+$I(X) W X," " S X=5,X=$I(X)+X W X,! W $I(Z(1),1E17),$I(Z(1),1),! W $D(Q),$I(Q,0),$D(Q),!
 Q
