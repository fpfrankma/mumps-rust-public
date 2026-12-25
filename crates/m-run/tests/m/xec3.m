xec3 S V=0 F I=1:1:3 X "G L"
 W V," " X "S V=5 G M"
 W V," ",$ST," " F I=1:1:3 X "S V=V_I Q  S V=""E"""
 W V," " F I=1:1:3 X "D ST Q:I=2  W I"
 W ! X "D ST" 
 X "G N"
 W "after ",! X "D @""ST"""
 D X W $ST,! Q
X X "G N"
 W "never" Q
L S V=V_I Q
M S V=V_"m"_$ST Q
N W "N",$ST," " Q
ST W $ST,$ST($ST-1,"PLACE")," " Q
