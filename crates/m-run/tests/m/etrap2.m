etrap2 ;unwinding with $ECODE still set
 S $ET="G H" D A W "after A ",$EC,!
 X "D B" W "after B",!
 S X=$$C W "C=",X,! Q
H W "H",$ST," ",$P($EC,",",2)," " I $ST>1 Q:$Q "" Q
 S $EC="" W ! Q:$Q "z" Q
A D A1 W "no" Q
A1 D A2 W "no" Q
A2 W 1/0 W "no" Q
B F I=1:1:3 D B1
 W "no" Q
B1 I I=2 S A=$P
 X:I=2 "W ^NOPE" W I Q
C() N X S X=$$D() W "no" Q 5
D() Q 1/0
