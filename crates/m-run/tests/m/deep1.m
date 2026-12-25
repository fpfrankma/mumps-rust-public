deep1 ;recursion
 W $$F(300),! S N=0 D R W N," ",$$G(400),!
 S X="S N=N-1 X:N X" S N=200 X X W N,! Q
F(N) Q:N<2 1 Q $$F(N-1)+N
R S N=N+1 D:N<1500 R Q
G(N) N A S A=N Q:'N 0 D  Q A
 . S A=$$G(N-1)+1
