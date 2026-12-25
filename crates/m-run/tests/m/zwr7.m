zwr7 ;
 S A=1,A(1)=2,A(1,"a")=3,A(1,"b",2)=4,A(2,"a")=5,A("x","a")=6,B1=1,B2=2,Cx=3
 ZWR A(*) W "-",! ZWR A(1,*) W "-",! ZWR A(,"a") W "-",! ZWR A(1:2,"a") W "-",! ZWR A(1:,*) W "-",! ZWR A(:1,*) W "-",! ZWR A(?1A,*) W "-",! ZWR ?1"B"1N W "-",! ZWR A,B1 W "-",!
 K ^G S ^G(1,2)=1,^G(2,2)="a""b"_$C(7)_"c",^G(3)=1.50,^G("s")="007" ZWR ^G W "-",! ZWR ^G(,2) W "-",! ZWR ^G(2:"z",*) W "-",! W $R,!
 S X="A(1,*)" ZWR @X S X="A" ZWR @X@(2) W ! ZWR $T,$ZT
 Q
