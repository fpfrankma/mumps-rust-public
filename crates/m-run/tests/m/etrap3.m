etrap3 ;$STACK after an error
 S $ET="D T" D A("x") W "end",! Q
A(P) S X=$$B(1) W "no" Q
B(Q) D  Q 1
 . X "S Z=NOPE"
T W $ST,"/",$ST(-1),! F I=0:1:$ST(-1) W I," ",$ST(I),"|",$ST(I,"PLACE"),"|",$ST(I,"MCODE"),"|",$ST(I,"ECODE"),!
 S $EC="" W $ST(-1),! F I=0:1:$ST(-1) W I," ",$ST(I),"|",$ST(I,"PLACE"),"|",$ST(I,"ECODE"),!
 Q
