jbe1 ;
 S $ET="W !,$ZS,"" T="",$T,! S $EC="""" G N"
 S I=0
N S I=I+1 W "case ",I," " I I>10 W "end",! Q
 G @("C"_I)
C1 J J1(1):(INPUT="nosuch.txt") W "ok ",$T,! G N
C2 J J1(2):(INPUT="nosuch.txt"):3 W "ok ",$T,! G N
C3 J J1(3):(OUTPUT="nodir/x.txt") W "ok ",$T,! G N
C4 J J1(4):(ERROR="nodir/x.txt"):2 W "ok ",$T,! G N
C5 J J1(5):(DEFAULT="nodir") W "ok ",$T,! G N
C6 J J1(6):(INPUT="SOCKET:x") W "ok ",$T,! G N
C7 J J1(7):(OUTPUT="SOCKET:x"):1 W "ok ",$T,! G N
C8 J J1(8):(DEFAULT="nodir"):1 W "ok ",$T,! G N
C9 J J1(9):(OUTPUT="") W "ok ",$T,! G N
C10 J J1(10):(ERROR="") W "ok ",$T,! G N
 Q
J1(X) S ^A(X)=1 Q
