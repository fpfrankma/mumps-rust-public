job1 J J1(1,"two",3.50):(OUTPUT="/dev/null":ERROR="/dev/null") D W("a") ZWR ^R K ^R
 S R="job1" J @"J2"^@R:(OUT="/dev/null":ERR="/dev/null"):5 W $T," " D W("b") W ^R("b"),! K ^R
 J J3(5)::1 D W("c") W ^R("c"),!
 S X=1 J J1(,X):(OUT="/dev/null":ERR="/dev/null") D W("a") ZWR ^R
 N $ET S $ET="W $P($ZS,"","",2,9),! S $EC="""""
 D A,B,C,D Q
W(N) N I F I=1:1:300 Q:$D(^R(N))#2  H .02
 Q
J1(A,B,C,D) M ^R("v","A")=A,^R("v","B")=B S:$D(C) ^R("v","C")=C S ^R("lev")=$ST_","_$ZL_","_$TL_","_$ZMODE_","_($J=$ZJOB)_","_$D(X)_$D(D) S ^R("a")=1 Q
J2 S ^R("b")=$IO_$T(+0)_$ST Q
J3(X) S ^R("c")=X*2 Q
A J NOPE Q
B J J1(1,2,3,4,5) Q
C J J2(1) Q
D J ^NOSUCH Q
