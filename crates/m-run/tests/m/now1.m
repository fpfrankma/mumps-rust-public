now1 ;
 N $ET S $ET="U $P W !,$ZS,! S $EC="""" Q"
 F W="NOWRAP","ZNOWRAP","WRAP","ZWRAP" W W,! D A,B,C
 S F="a.txt"
 D E1,E2,E3
 Q
A S F="a.txt" O @("F:(NEWVERSION:"_W_")") U F:WIDTH=5 W "abcdefghij",! C F D S Q
B O F:NEWVERSION U @("F:(WIDTH=5:"_W_")") W "abcdefghij",! K X ZSHOW "D":X C F D S W X("D",3),! Q
C O @("F:(NEWVERSION:"_W_")") K X ZSHOW "D":X C F W X("D",3),! Q
S O F:READONLY U F F  R X Q:$ZEOF  U $P W "[",X,"]" U F
 U $P C F W ! Q
E1 O "s"::"SOCKET" U "s":ZNOFILTER U $P W "ok",! C "s" Q
E2 U F:ZNOFILTER U $P W "ok",! Q
E3 O F U F:ZNOFILTER U $P C F W "ok",! Q
