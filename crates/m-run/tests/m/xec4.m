xec4 ;
 X "W $ST"
 W " a " X "D ST"
 W " b " X "D ST W $ST"
 W " c " X "W $ST D ST"
 W " d " X "S Z=1 D ST"
 W " e " X "D ST^xec4"
 W " f " X "D @""ST"""
 W " g " X "W $$F()"
 W " h " X "W $$F^xec4()"
 W " i " F I=1:1:2 X "W $ST"
 W " j " F I=1:1:2 X "D ST"
 W " k " I 1 X "W $ST"
 W " l " X:1 "W $ST"
 W " m " X "W $ST" 
 W " n " X "W $ST" ;c
 W " o " X "X ""W $ST"""
 W " p " X "I 1 W $ST"
 W " q " X "F I=1:1:2 W $ST"
 W " s " X "N Q W $ST"
 W " t " X "S A(1)=$ST W A(1),$ST(1,""PLACE"")"
 W " u " D
 . X "W $ST"
 . X "D ST"
 W " v " X "K X W $ST Q  W 5"
 W " w " X "W $ST Q:1  W 5"
 W " x " X "W $T(+1)"
 W " y " X "W $ST L +^A W $ST"
 W " z " X "D ST(1)"
 W ! Q
ST(A) W $ST,$ST($ST-1,"PLACE"),",",$ST($ST,"PLACE") Q
F() Q $ST_$ST($ST-1,"PLACE")
