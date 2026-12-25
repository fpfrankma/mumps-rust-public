estack1 ;the VistA way of trapping: $ESTACK
 D TOP W "top done",!
 S X=$$TOP2() W X,!
 Q
TOP N $ES,$ET S $ET="D:'$ES TRAP Q:$ES!'$Q  Q ""q"""
 D A W "no",! Q
A D  W "no",! Q
 . S X=$$B() W "no",!
B() D C Q 1
C W UND Q
TRAP W "trap ",$ST," ",$ES," ",$P($ZS,",",2,3),! S $EC="" Q
TOP2() N $ES,$ET S $ET="Q:$ES&$Q """" Q:$ES  S $EC="""" Q ""trapped"""
 S Y=$$B() Q "no"
