stack3 W $ST(0),"|",$ST(0,"PLACE"),"|",$ST(0,"MCODE"),"|",$ST(0,"ECODE"),"|",$ST(1),"|",$ST(-1),"|",$ST(1,"PLACE"),!
 D A X "D A" S X=$$B Q
A W $ST,":" F I=0:1:$ST+1 W $ST(I)," ",$ST(I,"PLACE"),","
 W ! Q
B() D  Q 1
 . D A
 N $ET S $ET="W $P($ZS,"","",2,9),! S $EC=""""" D C Q 1
C W $ST(1,"FOO") Q
