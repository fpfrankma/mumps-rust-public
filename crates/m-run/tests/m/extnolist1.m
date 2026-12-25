extnolist1 ;
 F I=1:1 S L=$T(D+I) Q:L=""  S L=$P(L,";",2,99) W L," => " D E W !
 Q
E N $ET S $ET="W $ST,$P($P($P($ZS,"","",2,4),""-"",3),"" because""),$P($ZS,"","",2) S $EC="""" Q:$Q ""t"" Q"
 X L
 Q
D ;
 ;W $$A
 ;W $$A()
 ;W $$C
 ;W $$C()
 ;W $$E1
 ;W $$E1()
 ;W $$D1
 ;W $$D1()
 ;D C
 ;D C()
 ;D E1
 ;D E1()
 ;D D1
 ;D D1()
 ;D D1(1)
 ;W $$C^extnolist1
 ;W $$C^extnolist1()
 ;S X="C" W $$@X
 ;S X="A" W $$@X
 ;S X="C^extnolist1" W $$@X
 ;W $$NO
 ;W $$NO()
 ;W $$F1
 ;W $$F1()
 Q
A Q
C W "c" Q 1
D1() Q 5
E1 W "e" Q
F1() W "f" Q
