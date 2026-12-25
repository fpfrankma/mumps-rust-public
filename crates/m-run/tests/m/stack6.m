stack6 ;
 D A(1) W $$B(2),! X "D C" W !
 D  W $ST,!
 . W $ST," ",$ST($ST)," ",$ST($ST,"PLACE")," ",$ST($ST,"MCODE"),!
 F I=1:1:1 W $ST D  W $ST,!
 . W $ST X "W $ST X ""W $ST""" W $ST
 W $ST(0)," ",$ST(0,"PLACE")," ",$ST(99),"|",$ST(99,"PLACE"),"|",$ST(0,"ECODE"),"|",!
 Q
A(X) F I=0:1:$ST W $ST(I),":",$ST(I,"PLACE"),":",$ST(I,"MCODE"),!
 Q
B(X) F I=0:1:$ST W $ST(I),":",$ST(I,"PLACE"),! 
 Q $Q
C F I=0:1:$ST W $ST(I),":",$ST(I,"PLACE"),"/"
 Q
