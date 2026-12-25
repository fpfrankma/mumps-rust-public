file3 ;
 S $ET="U $P W $P($ZS,"","",3),! S $EC="""" Q"
 D C W "c",! D D W "d",! D P W "p",!
 Q
C S F="file3.tmp" O F:NEWVERSION U F W "l1",! C F O F:(READONLY:EXCEPTION="G EOF") U F F I=1:1 R X
 Q
EOF U $P W "eof ",I,! C F Q
D O F:(READONLY:EXCEPTION="G DD") U F R X R X
 Q
DD U $P W "dd ",$P($ZS,",",3),! C F:DELETE Q
P S V="(NEWVERSION:STREAM)" O F:@V U F W "z" S V="DELETE" C F:@V W $ZSEARCH(F)="",! Q
