lock4 N $ET S $ET="W $P($P($ZS,"","",3,9),""-"",3),! S $EC=""""" 
 F I=1:1:14 W I," " D @("L"_I) TRO:$TL  L
 Q
S W " tl=",$TL," " ZSHOW "L" Q
L1 L +^A TS  L -^A D S Q
L2 L +^A TS  L +^A L -^A D S L -^A D S Q
L3 L +^A TS  L  D S Q
L4 L +^A TS  L ^B D S Q
L5 L +^A TS  L +^B L +^A TRO  D S Q
L6 TS  L +^A TS  L +^B TRO -1 D S Q
L7 L +^A F J=1:1:600 L +^A
 D S Q
L8 L (^A,^A) D S L +(^A,^A) D S L -(^A,^A) D S Q
L9 L +^A,+^B,+^A D S Q
L10 L ^A L ^B:0 W $T D S Q
L11 ZA ^A TS  ZD ^A D S Q
L12 L +^A TS  L ^A D S Q
L13 L +^A TS  L +^B TC  D S Q
L14 S N=0 L +^A TS () S N=N+1 L +^B L:N=2 +^C TRE:N<2  D S Q
