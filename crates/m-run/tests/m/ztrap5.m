ztrap5 ;$ZTRAP and $ETRAP exclude each other
 S $ET="W 1" W $ET,"|",$ZT,! S $ZT="W 2" W $ET,"|",$ZT,! D A W $ET,"|",$ZT,! D B W $ET,"|",$ZT,! D C W $ET,"|",$ZT,! Q
A N $ET W $ET,"|",$ZT," " S $ET="W 3" W $ET,"|",$ZT," " Q
B N $ZT W $ET,"|",$ZT," " S $ZT="W 4" W $ET,"|",$ZT," " Q
C N $ET,$ZT W $ET,"|",$ZT," " S $ZT="W 5" W $ET,"|",$ZT," " Q
