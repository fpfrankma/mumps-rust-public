view1 W $V("UNDEF")," " V "NOUNDEF" W $V("UNDEF")," [",A,"][",^B(1),"][",C(1,2),"][",A+1,"]" V "UNDEF" W $V("UNDEF"),!
 W $V("REGION","^X")," ",$V("GVFIRST")," ",$V("GVNEXT","DEFAULT"),"|",$V("PATCODE")," ",$V("LVNULLSUBS"),!
 N $ET S $ET="W $P($ZS,"","",2,9),! S $EC="""""
 D A,B,C V "undef" W $V("undef") Q
A W $V("NOPE") Q
B V "NOPE" Q
C W $V("REGION","abc") Q
