quit3 ;
 S $ET="W $P($ZS,"","",2,3),! S $EC="""" Q:$Q ""t"" Q"
 W $$A,! W $$B,! D C W "c",! D D W "d",! W $$E,! W $$F(3),! W $$G,! D H W "h",! W $$I,!
 Q
A Q
B X "Q 5" Q 6
C Q 1
D F I=1:1:3 Q 1
 Q
E F I=1:1:3 Q:I=2
 Q I
F(N) Q:N=0 "" Q $$F(N-1)_N
G D  Q "g"
 . Q
H D  Q
 . Q 1
I I 1 D G1 Q "i"
G1 Q:$Q "x" W "q=",$Q," " Q
