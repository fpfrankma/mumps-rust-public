halfref8 ; what $REFERENCE is after an undefined subscript in the target of SET
 D L0
 D L1
 D L2
 D L3
 D L4
 D L5
 D L6
 D L7
 D L8
 D L9
 D L10
 D L11
 D L12
 D L13
 D L14
 D L15
 D L16
 D L17
 D L18
 D L19
 Q
L0 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "0: "
 S ^%Z(U,1)=$I(Z) W "ok ",$R,!
 Q
L1 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "1: "
 S ^%Z(1,U)=$I(Z) W "ok ",$R,!
 Q
L2 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "2: "
 S ^%Z(1,U)=1 W "ok ",$R,!
 Q
L3 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "3: "
 S ^%Z(1,U)=$O(Z) W "ok ",$R,!
 Q
L4 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "4: "
 S ^(U)=$I(Z) W "ok ",$R,!
 Q
L5 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "5: "
 S ^(2,U)=$I(Z) W "ok ",$R,!
 Q
L6 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "6: "
 S ^(2,U)=1 W "ok ",$R,!
 Q
L7 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "7: "
 S ^%Z(1,U)=1/0 W "ok ",$R,!
 Q
L8 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "8: "
 S $P(^%Z(1,U),"^",2)=$I(Z) W "ok ",$R,!
 Q
L9 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "9: "
 S $E(^%Z(1,U),2)=$I(Z) W "ok ",$R,!
 Q
L10 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "10: "
 S ^%Z(1,U)=$I(Z)_V W "ok ",$R,!
 Q
L11 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "11: "
 S $P(^%Z(1,2),U,2)=$I(Z) W "ok ",$R,!
 Q
L12 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "12: "
 S ^%Z(1,2)=$I(Z)_V W "ok ",$R,!
 Q
L13 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "13: "
 S ^%Z(1,2)=V W "ok ",$R,!
 Q
L14 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "14: "
 S X="^%Z(1,U)" S @X=$I(Z) W "ok ",$R,!
 Q
L15 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "15: "
 S X="^%Z(1)" S @X@(1,U)=$I(Z) W "ok ",$R,!
 Q
L16 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "16: "
 S X="^%Z(1)" S @X@(1,U)=1 W "ok ",$R,!
 Q
L17 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "17: "
 S X="^%Z(1,U)=5" S @X W "ok ",$R,!
 Q
L18 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "18: "
 S X="^%Z(1,U)" S @X=1/0 W "ok ",$R,!
 Q
L19 N U,V,X,Y,Z S ^H(1)=1 N $ET S $ET="W $R,"" "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "19: "
 S X="^(3,U)" S @X=1 W "ok ",$R,!
 Q
