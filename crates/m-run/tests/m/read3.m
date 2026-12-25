read3 ;
 N $ET S $ET="W ""E "",$P($ZS,"","",3),! S $EC="""" Q"
 F I=1:1:4 R X W I,"[",X,"]",$ZEOF,$T,!
 R X W "[",X,"]",$ZEOF,!
 Q
