LOCKQ ; questions about LOCK, asked of YottaDB. Run by ask_locks.py. Helper jobs talk through ^Z.
 N I,T F I=1:1 S T=$T(ONE+I) Q:T'[";;"  D CASE($P(T,";;",2),$P(T,";;",3))
 Q
CASE(NAME,CODE) ;
 N $ET S $ET="W NAME,""|"",$P($P($ZS,"","",3),""-"",3),""|"" S $EC="""" G SHOW"
 L  I 0
 X CODE
 W NAME,"|",$T,"|"
SHOW ;
 N Z,K ZSH "L":Z
 S K="" F  S K=$O(Z("L",K)) Q:K=""  W:Z("L",K)'["MLG" Z("L",K),";"
 W ! TRO:$TL  L
 Q
ONE ;
 ;;plain replaces;;L ^A L ^B
 ;;plain list replaces;;L +^A L (^B,^C)
 ;;plain of a counted name;;L +^A,+^A,+^A L ^A
 ;;plus counts;;L +^A,+^A,+^A
 ;;minus counts;;L +^A,+^A,+^A L -^A
 ;;twice in a plain list;;L (^A,^A)
 ;;twice in a plus list;;L +(^A,^A)
 ;;twice in a plus list, held;;L +^A L +(^A,^B,^A)
 ;;twice in a minus list;;L +^A,+^A,+^A L -(^A,^A)
 ;;minus not held, $T was false;;L -^A
 ;;minus not held, $T was true;;S X=1 I X L -^A
 ;;minus a child of a held name;;L +^A L -^A(1)
 ;;minus a parent of a held name;;L +^A(1) L -^A
 ;;minus list half held;;L +^A L -(^A,^B)
 ;;own child and parent;;L +^A(1),+^A,+^A(1,2)
 ;;local and global;;L +A,+^A
 ;;order;;L +^B,+^A,+A(2),+A(10),+A("x"),+A,+^A(1)
 ;;order after a second plus;;L +^A,+^B,+^A
 ;;order after a second plus in the middle;;L +^A,+^B,+^C,+^B
 ;;order after a minus;;L +^A,+^A,+^B,+^C L -^A
 ;;order of a plus list;;L +(^C,^A,^B)
 ;;order after a list with held names;;L +^A,+^B,+^C L +(^B,^D,^A)
 ;;negative timeout, free;;L +^A:-1
 ;;zero timeout, free;;L +^A:0
 ;;minus with timeout;;L +^A L -^A:0
 ;;plus without timeout leaves $T;;L +^A
 ;;comma list is separate;;L ^A,^B
 ;;TS then lock, rollback;;TS  L +^A TRO
 ;;lock, TS, lock again, rollback;;L +^A TS  L +^A TRO
 ;;lock, TS, unlock, rollback;;L +^A TS  L -^A TRO
 ;;lock, TS, unlock all, rollback;;L +^A TS  L  TRO
 ;;lock twice, TS, unlock once, rollback;;L +^A,+^A TS  L -^A TRO
 ;;lock, TS, plain other, rollback;;L +^A TS  L ^B TRO
 ;;TS, lock, commit;;TS  L +^A TC
 ;;lock, TS, unlock, commit;;L +^A TS  L -^A TC
 ;;nested, rollback to 1;;TS  L +^A TS  L +^B TRO 1
 ;;nested, rollback to 1 then commit;;TS  L +^A TS  L +^B TRO 1 TC
 ;;nested, rollback all;;TS  L +^A TS  L +^B TRO
 ;;restart;;S X=0 TS ():T="BATCH" S X=X+1 L +^A(X) TRE:X<3  TC
 ;;restart, same name;;S X=0 TS () L +^A S ^Z("n")=1 TRE:$TR<2  TC
 ;;restart, held before;;L +^A TS () L +^A TRE:$TR<2  TC
 ;;restart, unlocked inside;;L +^A TS () L:$TR=0 -^A TRE:$TR<1  TC
 ;;restart, unlock all inside;;L +^A TS () L:$TR=0  TRE:$TR<1  TC
 ;;511 deep;;N J F J=1:1:511 L +^A
 ;;512 deep;;N J F J=1:1:512 L +^A
 ;
NEG ; the other job lets go after 2 seconds
 N X F X=0,-.5,-1,-2 D
 . L  K ^Z J BRIEF^LOCKQ F  Q:$G(^Z("ok"))  H .02
 . N T S T=$ZUT L +^A(1):X W "timeout ",X,", other holds for 2 s|",$T,"|waited ",$ZUT-T\1E6," s",!
 . L  F  Q:'$D(^Z("ok"))  H .02
 Q
BRIEF L +^A(1) S ^Z("ok")=1 H 2 L  K ^Z("ok") H
TWO ; what a second job sees
 K ^Z("go"),^Z("ok") J HOLD^LOCKQ F  Q:$G(^Z("ok"))  H .02
 N C F C="L ^A(1):0","L ^A(1,2):0","L ^A:0","L ^A(1,2,3):0","L ^A(2):0","L ^A(12):0","L A(1):0","L ^AA:0","L +^B L ^A(1):0","L +^B L +(^C,^A(1)):0","L +^B L (^C,^A(1)):0","L +^B L +^A(1):0","L +^B L ^A(1):.1","TS  L +^B L +^A(1):0 TC" D CASE("other holds ^A(1): "_C,C)
 S ^Z("go")=1 F  Q:'$D(^Z("go"))  H .02
 L +^A(1):5 D CASE("other job ended: +^A(1):5","L +^A(1):5")
 Q
HOLD L +^A(1) S ^Z("ok")=1 N I F I=1:1:900 Q:$G(^Z("go"))  H .02
 K ^Z("go") H
FAIR ; order in which waiters get it; whether a waiter for a list holds part of it meanwhile
 N R F R=1:1:5 D
 . K ^Z("q"),^Z("w") L ^A
 . N I F I=1:1:4 J WAIT^LOCKQ(I) F  Q:$G(^Z("w",I))  H .01
 . H .3 L  F  Q:$G(^Z("q"))=4  H .02
 . W "waiters served in order|" F I=1:1:4 W ^Z("q",I)," "
 . W !
 K ^Z("w") L ^B J LIST^LOCKQ F  Q:$G(^Z("w"))  H .01
 H .3 D CASE2("free part of a list another job waits for: +^A:0","L +^A:0") L
 F  Q:'$D(^Z("w"))  H .02
 Q
CASE2(NAME,CODE) X CODE W NAME,"|",$T,"|",! Q
WAIT(I) S ^Z("w",I)=1 L +^A S ^Z("q",$I(^Z("q")))=I L  H
LIST S ^Z("w")=1 L +(^A,^B) K ^Z("w") H
SELF ; the owner says LOCK ^A again while another waits for it: who has it next?
 N R,N S N=0 F R=1:1:20 D
 . K ^Z("w"),^Z("got") L ^A J GET^LOCKQ F  Q:$G(^Z("w"))  H .01
 . H .1 L ^A S N=N+$D(^Z("got")) L  F  Q:$G(^Z("got"))  H .01
 W "plain relock lets a waiter in, times of 20|",N,!
 Q
GET S ^Z("w")=1 L +^A S ^Z("got")=1 L  H
TIMES ;
 K ^Z("go"),^Z("ok") J HOLD^LOCKQ F  Q:$G(^Z("ok"))  H .02
 N T,X F X=.3,1.2 S T=$ZUT L +^A:X S T=$ZUT-T/1E6 W "timeout ",X," lasts between it and it+.5|",(T'<X)&(T<(X+.5)),!
 S ^Z("go")=1 F  Q:'$D(^Z("go"))  H .02
 Q
MANY ; a deadlock with timeouts ends by the timeouts only
 K ^Z("d") J DEAD^LOCKQ F  Q:$G(^Z("d"))  H .01
 L ^A S ^Z("d")=2 N T S T=$ZUT L +^B:2 W "deadlock, we wait 2 s and the other 6: do we get it|",$T,"|after 2 s|",($ZUT-T\1E6)=2,!
 L  F  Q:'$D(^Z("d"))  H .02
 W "and the other, once we give up|",^Z("t"),!
 Q
DEAD L ^B S ^Z("d")=1 N I F I=1:1:900 Q:$G(^Z("d"))=2  H .02
 L +^A:6 S ^Z("t")=$T L  K ^Z("d") H
