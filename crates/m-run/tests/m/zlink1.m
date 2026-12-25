zlink1 S F="tmpr.m" D W("tmpr W ""one"",! Q"),^tmpr D W("tmpr W ""two"",! Q"),^tmpr ZLINK "tmpr" D ^tmpr
 D W("tmpr W ""three"",! Q") ZL "tmpr.m" D ^tmpr W $T(+1^tmpr),!
 N $ET S $ET="W $P($ZS,"","",2,9),! S $EC=""""" D W("tmpr D W^zlink1(""tmpr W """"new"""",!"") ZL ""tmpr"" W ""old"",! Q") ZLINK "tmpr" D ^tmpr
 N $ET S $ET="W $P($ZS,"","",2,9),! S $EC=""""" VIEW "LINK":"RECURSIVE" D ^tmpr,^tmpr ZLINK "nothere"
 Q
W(X) O F:NEW U F W X,! C F U $P Q
