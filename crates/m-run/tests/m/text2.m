text2 N $ET S $ET="W $P($ZS,"","",2,9),! S $EC="""""
 D A,B,C
 F I=1:1 S L=$T(D+I) Q:L=""  W $P(L,";;",2),"|"
 W ! Q
A W $T(-1) Q
B S X=-1 W "[",$T(+X),"]",! Q
C S X="A B" W $T(@X) Q
D ;
 ;;a
 ;;b;;c
 ;;d
