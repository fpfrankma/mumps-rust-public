zgoto1 ;
 S B=$ZL D A W "after A ",$ZL,!
 D C W "no",! 
 Q
A D A1 W "no",! Q
A1 D A2 W "no",! Q
A2 ZG B+1:AX W "no",! Q
AX W "ax ",$ZL," ",$ST,! Q
C S X=$$C1() W "no",! Q
C1() F I=1:1:3 D C2
 Q 1
C2 ZG B:CX
CX W "cx ",$ZL,! D D W "D done",! ZG B:DX^zgoto1
DX W "dx ",$ZL,! S L="EX" ZG B:@L
EX W "ex",! D F W "f done",! X "ZG B:GX" W "no" Q
D D D1 W "no" Q
D1 ZG $ZL-1 W "no" Q
F D F1 W "f rest",! Q
F1 ZG -1 W "no" Q
GX W "gx ",$ZL,! D  W "no"
 . ZG 0
