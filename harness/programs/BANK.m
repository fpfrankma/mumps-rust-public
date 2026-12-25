BANK ; jobs move money between accounts in transactions; the total must never change. Run on our engine.
 K ^A,^LOG,^DONE,^BAD,^R S N=8,W=6,M=$S($ZCMDLINE:$ZCMDLINE,1:3000) F I=1:1:N S ^A(I)=1000
 F J=1:1:W J MOVE^BANK(J,N,M)
 F J=1:1:2 J LOOK^BANK(J,N,W)
 F  Q:$G(^DONE)=(W+2)  H .1
 S T=0 F I=1:1:N S T=T+^A(I)
 S I="" F  S I=$O(^BAD("error",I)) Q:I=""  W "job ",I," stopped: ",^(I),!
 S L=0,I="" F  S I=$O(^LOG(I)) Q:I=""  S J="" F  S J=$O(^LOG(I,J)) Q:J=""  S L=L+1
 W "total ",T,", moves logged ",L,", bad sums seen ",$G(^BAD,0),", looks ",$G(^R("look")),", restarts ",$G(^R("move")),!
 F I=1:1:N S S=1000,J="" F  S J=$O(^LOG(J)) Q:J=""  S K="" F  S K=$O(^LOG(J,K)) Q:K=""  S X=^(K) S:$P(X,"^")=I S=S-$P(X,"^",3) S:$P(X,"^",2)=I S=S+$P(X,"^",3) W:$O(^LOG(J,K))=""&($O(^LOG(J))="")&(S'=^A(I)) "account ",I," does not fit its log",!
 Q
MOVE(J,N,M) N $ET S $ET="S ^BAD(""error"",J)=$ZS H"
 N R S R=0 F K=1:1:M S A=$R(N)+1,B=$R(N)+1,X=$R(50) D
 . TS (A,B,X,K):SERIAL
 . S:$TR R=R+1
 . S ^A(A)=^A(A)-X S ^A(B)=^A(B)+X S ^LOG(J,K)=A_"^"_B_"^"_X
 . I $R(20)=0 TRO  S ^LOG(J,K)="0^0^0" Q
 . TC
 S R=$I(^R("move"),R),R=$I(^DONE) Q
LOOK(J,N,W) N $ET S $ET="S ^BAD(""error"",""L""_J)=$ZS H"
 N C S C=0 F  Q:$G(^DONE)'<W  D
 . TS ():SERIAL  S S=0 F I=1:1:N S S=S+^A(I)
 . TC  S C=C+1 I S'=(1000*N) S R=$I(^BAD)
 S R=$I(^R("look"),C),R=$I(^DONE) Q
