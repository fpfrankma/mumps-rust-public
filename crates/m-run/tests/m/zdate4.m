zdate4 ;
 F D=66000,1,"66000,3661" F F="","0","1","2","3","4","12","24","60","02","1.0"," ","a","-1" D Z
 F F="DD","MM","YY","YEAR","YYYY","YYYYY","MON","DAY","DD-MON-YEAR","24:60:SS","12:60 AM","dd","AM","SS","DD/MM\YY","DD DD","DD""x""","Y","M","D","MO","DDD","YYY","YYYYYYY","12","24;60","DD_MM","60","MM DD YEAR 24:60","AM AM","MONMON" S D="66000,45296" D Z
 S D=66000,F="DD MON DAY" W $ZD(D,F,"a,b,c,d,e,f,g,h,i,j,k,l","s,m,t,w,t,f,s"),! W $ZD(D,"MON",""),"|",$ZD(D,"MON","a,b"),"|",$ZD(D,"DAY","","x"),"|",!
 Q
Z N $ET S $ET="W ""ERR "",$P($ZS,"","",3,4),! S $EC=""""" 
 W D,"/",F," = " W $ZD(D,F),!
 Q
