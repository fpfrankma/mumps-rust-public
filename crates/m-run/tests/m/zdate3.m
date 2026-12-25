zdate3 ;
 F C=32:1:126 D Z("DD"_$C(C)_"MM")
 W ! F F="MONTH","YEARS","YYYY","YYYYMMDD","DD MO","MONDAY","DAYMON","12AM","1224","2460","60SS","6","1","12","SSS","AMPM","YEARDD" W F,"=" D Z(F) W !
 F S="66000,0","66000,43200","66000,43260","66000,3600","66000,46800" F F="12:60 AM","24" W S,"=" D Z(F,S) W !
 F C="MM:DD","DD:MM","MM:60","60:MM","24MM" W C,"=" D Z(C) W !
 Q
Z(F,S) N $ET S $ET="S $EC=""""" 
 W $ZD($G(S,"66000,45296"),F),"|"
 Q
