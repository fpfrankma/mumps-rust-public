merge1 ;MERGE
 N $ET S $ET="W ""ERR "",$P($ZS,"","",2,9),! S $EC="""""
 S A=1,A(1)=2,A(1,2)=3,A("x")=4,B(5)=5,B(1)=9
 M B=A ZWR B
 M ^G=A ZWR ^G
 M C(1,2)=^G(1) ZWR C
 M ^H(3)=^G ZWR ^H
 K C M C=A(1) ZWR C M C(9)=UND,C=A("nope") ZWR C
 M C=A,^H=^G("x") ZWR C W $D(^H),^H,!
 S X="A(1)",Y="^G(7)" M @Y=@X ZWR ^G
 M D(1)=A,D(2)=B(1) ZWR D
 D E1,E2,E3,E4,E5 Q
E1 M A=A(1) W "no",! Q
E2 M A(1,2,3)=A(1) W "no",! Q
E3 M ^G(1)=^G W "no",! Q
E4 M A=A ZWR A Q
E5 M A(1)=A(2) W $D(A(1)),! Q
