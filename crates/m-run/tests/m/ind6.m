ind6 ;more places for indirection
 S V="X",W="Y" N @V S @V=1 W X,! S L="A,B",(A,B)=1 D N1 W A,B,!
 S T="ind6",O=1 D @"L1"^@T,@"L1^ind6",L2^@T,@"L1"+O^ind6 G @"L3"
L1 W "L1 " Q
 W "+1 " Q
L2 W "L2 " Q
L3 W "L3",! S R="$$F(2)" X "W "_R W $$@"F"^ind6(3),!
 S A="1,2",B="x" F I=@"O":1:@"O"+2 W I
 W ! S K="W",K(1)="""q"",!" W @K(1) S E="$$F(1)" I @"O" W "ok",!
 S Y="@Z",Z="M",M=5 W @Y,$S(@"O":@Y,1:0),! S @V@(1)=2 M @"NN"=@V ZWR NN
 Q
N1 N @L W $D(A),$D(B)," " S A=2 N (@"L") W $D(A),$D(L)," " Q
F(X) Q X*2
