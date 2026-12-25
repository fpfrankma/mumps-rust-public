text5 ; first
 W $T(+1),!,$T(+2)'="",!,$T(A),!,$T(A+1),!,$T(A+99),"|",$T(NONE),"|",$T(+0),"|",$T(^text5),"|",$T(+3^nortn),!
	W $T(B),!	; tabs
 S L="A",R="text5",N=1 W $T(@L),!,$T(@L+N^@R),!,$T(@"A+1^text5"),!,$T(A+N-1),! W $L($T(C)),!
 W $T(A+-1)'="",$T(+-0),! ZP A ZP A+1:B ZP +1
 Q
A(X) ;; data ; more
 ;;second	tab
B	W "x"	;c
C 
