ind5 ;errors in indirection
 N $ET S $ET="W $P($ZS,"","",3,9),! S $EC="""""
 F X="","1","A B","A(","A(1","A)","A+1","$X","-A","^","^A(","@","@B","A.B","%","9A","abc","""x""","a_b" W X,": " D E
 F X="A=","=1","A=1,","A,B","(A=1","(A,B)=1 ","$X","A 1","1=1" W X,": " D S
 F X="A^","^","A+","A(1","1 2","A^B^C" W X,": " D D
 Q
E W $D(@X),! Q
S S @X W ! Q
D D @X W ! Q
