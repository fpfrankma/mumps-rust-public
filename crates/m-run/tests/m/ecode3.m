ecode3 ;
 N $ET S $ET="G T" W "[",$EC,"]",! D A W "after [",$EC,"] ",$ST,"/",$ES,!
 S $EC=",U5,U6," W "no",!
T W "T ",$EC," ",$ST," ",$ES," ",$ST(-1)," ",$ST($ST(-1),"ECODE")," ",$ST($ST(-1),"PLACE"),! S $EC="" W "[",$EC,"] ",$ST(-1),! Q:$ST  Q
A N $ES S X=$ES D B W "a [",$EC,"]",! Q
B N $ET S $ET="W ""in "",$ES,$ST,! S $EC=""""" D C W "no" Q
C D  Q
 . S X=1/0
