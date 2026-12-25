joblock1 ;
 K ^S J H^joblock1 F I=1:1:200 Q:$D(^S("held"))  H .05
 L +^R:0 W $T L +^R(1):0 W $T L +^Q:0 W $T L ^R:0 W $T,! S ^S("go")=1 L ^R:10 W $T,$G(^S("done")),! L
 Q
H L ^R S ^S("held")=1 F I=1:1:200 Q:$D(^S("go"))  H .05
 S ^S("done")=1 L  Q
