goto1 ;
 S N=0
A S N=N+1 G A:N<3 W N,!
 G B:0,C:1,D
B W "B",! Q
C W "C",! G D+1
D W "D",!
 W "D1",! G E^goto1
 W "no"
E F I=1:1:5 W I G F:I=3
F W " F",I,!
 F I=1:1:2 F J=1:1:5 I J=3 G G
G W I,J,!
 D H W "back",!
 S L="K" G @L
 W "no"
H G H2
 Q
H2 W "H2 " Q
K W "K",! S L="M^goto1" G @L
M W "M",! S L="goto1" G N^@L
N W "N",! S R="goto1",L="O" G @L^@R
O W "O",! S X=1 G P:X=0,@("Q1:X=1")
P W "P",! Q
Q1 W "Q1",!
 G R+$$ONE
ONE() Q 1
R W "no"
 W "R1",!
 Q
