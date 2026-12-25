argcnt2 ;
 D T("D A(1,2)"),T("D A^argcnt2(1,2)"),T("D @""A(1,2)"""),T("D @""A^argcnt2""@(1,2)"),T("W $$A(1,2)"),T("W $$A^argcnt2(1,2)"),T("D A(1/0,2)"),T("D A(.X,1/0)"),T("D ^ATN(1,2)"),T("J A(1,2)")
 D U("D A(1,2)") D A1,A2,A3,A4,A5,A6
 Q
T(L) N $ET S $ET="W $ST,"" "",$P($ZS,"","",2,3),! S $EC="""" Q:$Q ""t"" Q"
 W L," : " X L W "=" Q
U(L) N $ET S $ET="G UT"
 W L," : " X L W "after",! Q
UT W $ST,$ST(-1)," " F I=1:1:$ST(-1) W $ST(I,"PLACE")," "
 W ! S $EC="" Q
A1 N $ET S $ET="W $ST,"" "",$P($ZS,"","",2,3),! S $EC="""" Q" D A^argcnt2(1,2) W "after",! Q
A2 N $ET S $ET="W $ST,"" "",$P($ZS,"","",2,3),! S $EC="""" Q" D @"A(1,2)" W "after",! Q
A3 N $ET S $ET="W $ST,"" "",$P($ZS,"","",2,3),! S $EC="""" Q" S L="A" D @L@(1,2) W "after",! Q
A4 N $ET S $ET="W $ST,"" "",$P($ZS,"","",2,3),! S $EC="""" Q" D @L^argcnt2(1,2) W "after",! Q
A5 N $ET S $ET="W $ST,"" "",$P($ZS,"","",2,3),! S $EC="""" Q" D @L^@"argcnt2"(1,2) W "after",! Q
A6 N $ET S $ET="W $ST,"" "",$P($ZS,"","",2,3),! S $EC="""" Q:$Q ""t"" Q" S X=$$A^argcnt2(1,2) W "after",! Q
A(P) W "in" Q 5
