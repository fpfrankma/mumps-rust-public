file2 ;
 S F="file2.tmp" O F:NEWVERSION U F W "one",!,"two",!!,"four" C F
 O F:READONLY U F F I=1:1 R X(I) Q:$ZEOF
 C F ZWR X
 O F:APPEND U F W "five",! C F K X O F:READONLY U F F I=1:1 R X(I) Q:$ZEOF
 U $P C F ZWR X
 O F:(REWIND:READONLY) U F R X#2,Y,*Z U $P W X,"|",Y,"|",Z,! C F
 O F U F W "abc",$X,",",$Y,! W "x" S A=$X,B=$Y,C=$IO U $P W A,B,C,$IO=$P,! C F:DELETE
 W $ZSEARCH(F)="",!
 Q
