set2 ;order of evaluation in SET
 K ^A,^B,^C
 S ^A($$S(1),$$S(2))=$$S(3) W !
 S (B($$S(1)),B($$S(2)))=$$S(3) W !
 S $P(B($$S(1)),$$S("^"),$$S(2))=$$S(3) W !
 S I=1 S A(I)=$$INC() W $D(A(1)),$D(A(2)),!
 K A,B S I=1,(A(I),I,B(I))=5 ZWR A,B
 S I=1 S $P(D(I),"^",I)=$$INC() ZWR D
 S X="I" S A(@X)=$$INC() ZWR A
 S X=1 S X(X)=$$XS() ZWR X
 Q
S(X) W X," " Q X
INC() S I=I+1 Q I
XS() S X=7 Q "xs"
