halfref9 S $ZCOMPILE="-NOWARNING"
 D L0(1),L0(2),L0(3),L0(4)
 D L1(1),L1(2),L1(3),L1(4)
 D L2(1),L2(2),L2(3),L2(4)
 D L3(1),L3(2),L3(3),L3(4)
 D L4(1),L4(2),L4(3),L4(4)
 D L5(1),L5(2),L5(3),L5(4)
 D L6(1),L6(2),L6(3),L6(4)
 D L7(1),L7(2),L7(3),L7(4)
 D L8(1),L8(2),L8(3),L8(4)
 D L9(1),L9(2),L9(3),L9(4)
 D L10(1),L10(2),L10(3),L10(4)
 D L11(1),L11(2),L11(3),L11(4)
 D L12(1),L12(2),L12(3),L12(4)
 D L13(1),L13(2),L13(3),L13(4)
 D L14(1),L14(2),L14(3),L14(4)
 D L15(1),L15(2),L15(3),L15(4)
 D L16(1),L16(2),L16(3),L16(4)
 D L17(1),L17(2),L17(3),L17(4)
 Q
T(N) N $ET S $ET="S $EC="""" Q" K ^%Z S ^%Z(1,2)=3 K ZZ
 I N=1 S ^%Z("","+7",ZZ)=1 Q
 I N=2 S ^%Z(1,ZZ)=1 Q
 I N=3 S ^%Z("",ZZ)=1 Q
 I N=4 S ^%Z("","7",ZZ,1)=1 Q
 Q
L0(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"0.",N," ",$R," : " K ^("B","c") W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L1(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"1.",N," ",$R," : " S ^("B")=1 W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L2(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"2.",N," ",$R," : " S ^("B","c")=1 W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L3(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"3.",N," ",$R," : " W $G(^("B")) W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L4(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"4.",N," ",$R," : " W $D(^("B","c")) W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L5(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"5.",N," ",$R," : " W $O(^("")) W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L6(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"6.",N," ",$R," : " W $O(^("B")) W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L7(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"7.",N," ",$R," : " W $O(^("B","")) W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L8(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"8.",N," ",$R," : " W $Q(^("B")) W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L9(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"9.",N," ",$R," : " M ^("B")=Z W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L10(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"10.",N," ",$R," : " S ^("")=1 W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L11(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"11.",N," ",$R," : " W $NA(^("B")) W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L12(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"12.",N," ",$R," : " W ^("B") W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L13(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"13.",N," ",$R," : " S X=$I(^("B")) W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L14(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"14.",N," ",$R," : " S ^("B")=1,^("C")=2 W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L15(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"15.",N," ",$R," : " K ^("B") W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L16(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"16.",N," ",$R," : " ZK ^("B") W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
L17(N) N X,$ET S $ET="W ""ERR "",$P($P($ZS,"","",3),""-"",3),"" "",$P($ZS,""variable: "",2),"" "",$R S $EC="""" Q" D T(N) W !,"17.",N," ",$R," : " W $ZP(^("B")) W " ok ",$R N Y S Y="^%Z" F  S Y=$Q(@Y) Q:Y=""  W "|",Y,"=",@Y
 Q
