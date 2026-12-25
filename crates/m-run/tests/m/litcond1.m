litcond1 ;literals as conditions, and what is wrong behind them
 D L0
 D L1
 D L2
 D L3
 D L4
 D L5
 D L6
 D L7
 D L8
 D L9
 D L10
 D L11
 D L12
 D L13
 D L14
 D L15
 D L16
 D L17
 D L18
 D L19
 D L20
 D L21
 D L22
 D L23
 D L24
 D L25
 D L26
 D L27
 Q
L0 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "0: "
 I "1E2001" W 1 W !
 Q
L1 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "1: "
 W:"1E2001" 1 W !
 Q
L2 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "2: "
 W:"1E2"_"001" 1 W !
 Q
L3 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "3: "
 W $S("1E2001":1,1:2) W !
 Q
L4 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "4: "
 I ("1E2001") W 1 W !
 Q
L5 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "5: "
 S A=1 I A,"1E2001" W 1 W !
 Q
L6 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "6: "
 S X="W:""1E2001"" 1" X X W !
 Q
L7 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "7: "
 S A="1E2001" I A W 1 W !
 Q
L8 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "8: "
 S X="1E2001"&1 W X W !
 Q
L9 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "9: "
 W 0&$FOO(1) W !
 Q
L10 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "10: "
 W 0&(1+$FOO(1)) W !
 Q
L11 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "11: "
 W 0&1E99 W !
 Q
L12 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "12: "
 W 1!$FOO W !
 Q
L13 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "13: "
 W 0&(0&$FOO(1)) W !
 Q
L14 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "14: "
 S A=0 W A&$FOO(1) W !
 Q
L15 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "15: "
 W 0&(1/0) W !
 Q
L16 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "16: "
 W 0&$L($FOO(1)) W !
 Q
L17 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "17: "
 W 0&^A($FOO(1)) W !
 Q
L18 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "18: "
 W 0&A($FOO(1)) W !
 Q
L19 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "19: "
 W 5,0&(A&$FOO(1)),6 W !
 Q
L20 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "20: "
 W 0&($FOO(1)?1N) W !
 Q
L21 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "21: "
 W 0&(1_$FOO(1)) W !
 Q
L22 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "22: "
 W 0&(A=$FOO(1)) W !
 Q
L23 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "23: "
 W 0&($FOO(1)=2) W !
 Q
L24 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "24: "
 ZFOO:0 X  W 1 W !
 Q
L25 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "25: "
 W ("a")_UU W !
 Q
L26 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "26: "
 W (1)+1_UU W !
 Q
L27 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "27: "
 S A="2,(1)_UU" W @A W !
 Q
