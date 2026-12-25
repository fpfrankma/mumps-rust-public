do2 ;argument errors
 N $ET S $ET="W ""ERR "",$P($ZS,"","",2,3),"" "",$P($ZS,"","",4,9),! S $EC="""""
 D T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12
 Q
T1 D L2(1,2,3) W "no",! Q
T2 D L0(1) W "no",! Q
T3 D NOSUCH W "no",! Q
T4 D X^NOSUCH W "no",! Q
T5 D NOLAB^do2 W "no",! Q
T6 D L0() W "ok?",! Q
T7 D L2 W "ok",! Q
T8 W $$L2(1) W "no",! Q
T9 W $$L0() W "no",! Q
T10 D L2+1 W "ok",! Q
T11 D +1000^do2 W "no",! Q
T12 W $$LV(1),! D LV(1) W "D of value ok",! Q
L0 W "L0 " Q
L2(A,B) W $D(A),$D(B)," " Q
LV(A) Q A
