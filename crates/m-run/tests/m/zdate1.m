zdate1 S H="67928,46535"
 F F="","MM/DD/YY","DD-MON-YYYY","YYYY-MM-DD 24:60:SS","DAY MON DD, YEAR 12:60:SS AM","24:60","YY","YYYYYY","YEAR DAY","12:60 AM,","MM","1" W F,"=",$ZD(H,F),!
 F D=0,1,-1,"0,1","1,43200","1,43199","1,86399",47117,58073,21550,94657 W D,"=",$ZD(D,"YYYY-MM-DD DAY 12:60:SS AM"),!
 W $ZD(H,"MON DAY","a,b,c,d,e,f,g,h,i,j,k,l","A,B,C,D,E,F,G"),! W $ZD(""),!
 S $ZDATEFORM=1 W $ZD(H)," ",$ZD(1)," ",$ZD(30000),!
 N $ET S $ET="W $P($ZS,"","",2,9),! S $EC="""""
 D A,B Q
A W $ZD(1,"MONTH") Q
B W $ZD("1,86400","24") Q
