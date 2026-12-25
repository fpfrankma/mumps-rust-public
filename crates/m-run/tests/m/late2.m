late2 ;when a variable without a value is noticed, seen from $REFERENCE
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
 D L20
 D L21
 D L22
 D L23
 D L24
 D L25
 D L26
 Q
L0 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "0: "
 S ^H(1,2,3)=1 S X=UU=1!$G(^%Z(99,AA)) W !
 Q
L1 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "1: "
 S ^H(1,2,3)=1 I UU]1!(^%Z(99,AA)) W !
 Q
L2 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "2: "
 S ^H(1,2,3)=1 S X=1=UU!$G(^%Z(99,AA)) W !
 Q
L3 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "3: "
 S ^H(1,2,3)=1 S X=1=^H(1)!$G(^%Z(99,AA)) W !
 Q
L4 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "4: "
 S ^H(1,2,3)=1 S X=UU=1&$G(^%Z(99,AA)) W !
 Q
L5 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "5: "
 S ^H(1,2,3)=1 S X=(UU?1N)!$G(^%Z(99,AA)) W !
 Q
L6 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "6: "
 S ^H(1,2,3)=1 S X=(UU=1!0)!$G(^%Z(99,AA)) W !
 Q
L7 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "7: "
 S ^H(1,2,3)=1 S X=(UU=1)=1!$G(^%Z(99,AA)) W !
 Q
L8 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "8: "
 S ^H(1,2,3)=1 S X=UU+1=1!$G(^%Z(99,AA)) W !
 Q
L9 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "9: "
 S ^H(1,2,3)=1 S X='UU!$G(^%Z(99,AA)) W !
 Q
L10 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "10: "
 S ^H(1,2,3)=1 S X='(UU=1)!$G(^%Z(99,AA)) W !
 Q
L11 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "11: "
 S ^H(1,2,3)=1 S X=UU'=1!$G(^%Z(99,AA)) W !
 Q
L12 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "12: "
 S ^H(1,2,3)=1 S X=UU(1)=1!$G(^%Z(99,AA)) W !
 Q
L13 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "13: "
 S ^H(1,2,3)=1 S X=$S(UU=1:1,1:2)!$G(^%Z(99,AA)) W !
 Q
L14 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "14: "
 S ^H(1,2,3)=1 S X=0!(UU=1!$G(^%Z(99,AA))) W !
 Q
L15 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "15: "
 S ^H(1,2,3)=1 S X=UU=^H(1,2)!$D(^%Z(99,AA)) W !
 Q
L16 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "16: "
 S ^H(1,2,3)=1 S X=^H(1,2,3)=UU!$D(^%Z(99,AA)) W !
 Q
L17 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "17: "
 S ^H(1,2,3)=1 W ($G(Y)[(10)'>(B)'!"")[($G(^(.5,0))) W !
 Q
L18 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "18: "
 S ^H(1,2,3)=1 W $O(XX(U1),$G(U2,-1)) W !
 Q
L19 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "19: "
 S ^H(1,2,3)=1 W $O(XX(U1)) W !
 Q
L20 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "20: "
 S ^H(1,2,3)=1 W $O(X(U1),1/0) W !
 Q
L21 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "21: "
 S ^H(1,2,3)=1 W $Q(XX(U1),$G(U2,-1)) W !
 Q
L22 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "22: "
 S ^H(1,2,3)=1 W $Q(XX(U1)) W !
 Q
L23 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "23: "
 S ^H(1,2,3)=1 D NOPE^late2(U1) W !
 Q
L24 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "24: "
 S ^H(1,2,3)=1 D ^late2(U1) W !
 Q
L25 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "25: "
 S ^H(1,2,3)=1 D L0^late2(U1,1/0) W !
 Q
L26 N $ET S $ET="W $R,"" ERR "",$P($P($ZS,"","",3),""-"",3),! S $EC="""" Q" W "26: "
 S ^H(1,2,3)=1 S A="NOPE" D @A@(1/0) W !
 Q
