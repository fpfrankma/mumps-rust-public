zwr2 S ^G=1,^G(1)=2,^G(1,"b")=3,^G("z",0)=$C(200),^H(1)="x" ZWR ^G W $R,!
 ZWR ^G(1,*) W $R,!
 ZWR ^G("z":) W "--",!
 ZWR ^G(:"a") W "--",!
 ZWR ^G("z",0),^H
 ZWR ^?1"G" W "--",!
 ZWR ^?.E(1)
 S X="^G(1)" ZWR @X S X="^G" ZWR @X
 Q
