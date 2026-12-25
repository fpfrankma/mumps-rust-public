ofs1 ;
 N $ET S $ET="W "" "",$P($ZS,"","",2,9) S $EC="""" Q"
 S F="FF.m" O F:NEWVERSION U F W "FF W ""0"" Q",!," W ""1"" Q",!," W ""2"" Q",!,"L W ""3"" Q",!," W ""4"" Q",! C F
 F X="+0^FF","+1^FF","+2^FF","+-1^FF","+5^FF","+6^FF","+7^FF","FF+0^FF","FF+4^FF","FF+5^FF","L+1^FF","L+2^FF","L-1^FF","L+-1^FF","FF+-1^FF","+1.5^FF","OFS+99" W !,X," " D D,G,Z,J
 W ! D +1^FF,+0^FF,+2^FF,+5^FF W " ",$T(+2^FF),"|",$T(+0^FF),"|",$T(FF+2^FF) S I=2 D +I^FF,FF+I^FF
 W ! Q
D D @X Q
G G @X
Z ZG $ZL:@X
J J @X Q
