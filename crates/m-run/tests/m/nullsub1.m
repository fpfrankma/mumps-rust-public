nullsub1 S A("")=1,A("",2)=3,A(1)=4 ZWR A W $D(A("")),$O(A("")),"|",$O(A(""),-1),"|",$O(A(1),-1),"|",$Q(A)," ",$Q(A("")),!
 S X="" F  S X=$O(A(X)) Q:X=""  W X,"," 
 W ! N $ET S $ET="W $P($P($ZS,"","",2,9),""database file""),$P($ZS,""variable"",2),"" "",$EC,! S $EC="""""
 S ^G(1)=1 D A,B,C W $D(^G("")),$G(^G(""),"x"),$O(^G("")) K ^G("") W $D(^G) Q
A S ^G("")=1 Q
B S ^G(1,"",2)=1 Q
C M ^G=A Q
