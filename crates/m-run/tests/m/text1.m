text1	;first line
	W "[",$T(text1),"]",!
	W "[",$T(+0),"]",!,"[",$T(+1),"]",!,"[",$T(+2),"]",!
	W "[",$T(A),"]",!,"[",$T(A+1),"]",!,"[",$T(A+2),"]",!,!
	W "[",$T(NOPE),"]",!,"[",$T(+999),"]",!,"[",$T(X^NOPE),"]",!
	W "[",$T(+1^other),"]",!,"[",$T(L^other),"]",!,"[",$T(L+1^other),"]",!,"[",$T(^other),"]",!
	S L="A",N=1,R="other" W "[",$T(@L),"]",!,"[",$T(@L+N),"]",!,"[",$T(+N^@R),"]",!
	S E="A+1^text1" W "[",$T(@E),"]",!
	S E="+2" W "[",$T(@E),"]",!
	W "[",$T(B),"]",!,"[",$T(1),"]",!
	Q
A	;;one;two
	;;three  ;four
B(X,Y)	; formals
1	; number
#ROUTINE other
other ; head
L ;;data
  ;;more	tab
