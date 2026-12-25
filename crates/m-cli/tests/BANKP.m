BANKP ; harness/programs/BANK.m with every mover and looker as a program of its own on one database.
 ; -run SETUP^BANKP, then any number of -run MOVE^BANKP number moves and -run LOOK^BANKP number, then -run CHECK^BANKP
SETUP K ^A,^LOG,^BAD,^R,^END S ^N=8 F I=1:1:^N S ^A(I)=1000
 Q
MOVE N $ET S $ET="S ^BAD(""error"",$J)=$ZS H"
 S J=+$ZCMDLINE,M=$P($ZCMDLINE," ",2),N=^N,R=0 F K=1:1:M S A=$R(N)+1,B=$R(N)+1,X=$R(50) D
 . TS (A,B,X,K):SERIAL
 . S:$TR R=R+1
 . S ^A(A)=^A(A)-X S ^A(B)=^A(B)+X S ^LOG(J,K)=A_"^"_B_"^"_X
 . I $R(20)=0 TRO  S ^LOG(J,K)="0^0^0" Q
 . TC
 S R=$I(^R("move"),R) Q
LOOK N $ET S $ET="S ^BAD(""error"",$J)=$ZS H"
 S C=0 F  D  Q:$G(^END)
 . TS ():SERIAL  S S=0 F I=1:1:^N S S=S+^A(I)
 . TC  S C=C+1 I S'=(1000*^N) S R=$I(^BAD)
 S R=$I(^R("look"),C) Q
CHECK S T=0 F I=1:1:^N S T=T+^A(I),S(I)=1000
 S (L,W)=0,J="" F  S J=$O(^LOG(J)) Q:J=""  S K="" F  S K=$O(^LOG(J,K)) Q:K=""  S L=L+1,X=^(K) D
 . I X S A=+X,B=$P(X,"^",2),X=$P(X,"^",3),S(A)=S(A)-X,S(B)=S(B)+X
 F I=1:1:^N S:S(I)'=^A(I) W=W+1
 S E="",N=0 F  S E=$O(^BAD("error",E)) Q:E=""  S N=N+1 W ^(E),!
 W "total ",T," moves ",L," bad sums ",$G(^BAD,0)," accounts that do not fit the log ",W," errors ",N,!
 W "looks ",$G(^R("look"))," restarts ",$G(^R("move")),!
 Q
