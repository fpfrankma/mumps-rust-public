stack1 ;$STACK in all forms
 D L1
 S X=$$L2() X "D L3"
 N $ET S $ET="D SHOW S $EC="""""
 D E1 W "after",!
 S Z="D E2" X Z W "after2",!
 W $ST(-1),"/",$ST(0),"/",$ST(1),"/",$ST(5),"/",$ST(0,"PLACE"),"/",$ST(0,"MCODE"),"/",$ST(0,"ECODE"),!
 Q
L1 W $ST,$ZL,$ES," ",$ST(1)," ",$ST(1,"PLACE")," ",$ST(1,"MCODE")," ",$ST(0,"PLACE")," ",$ST(-1),! Q
L2() W $ST,$ZL,$ES," ",$ST(1)," ",$ST(1,"PLACE"),! D  Q 1
 . W $ST(2)," ",$ST(2,"PLACE")," ",$ST(1,"PLACE")," ",$ST(1,"MCODE"),!
L3 W $ST," ",$ST(1)," ",$ST(1,"PLACE")," ",$ST(1,"MCODE")," ",$ST(2)," ",$ST(2,"PLACE"),! Q
E1 D E1A Q
E1A W 1/0 Q
E2 D  Q
 . S X=$$E3()
E3() W UND Q 1
SHOW N I W "S:",$ST," ",$ST(-1)," ",$EC,! F I=0:1:$ST(-1) W I,":",$ST(I),"|",$ST(I,"PLACE"),"|",$ST(I,"MCODE"),"|",$ST(I,"ECODE"),!
 Q
