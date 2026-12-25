zlk2 ; ZLINK with options for the compiler
 F I=1:1:6 S F="zlkb"_I_".m" O F:NEWVERSION U F W "zlkb"_I_" W ""in"",! Q",!," W $FOO(1)",! C F U 0
 ZLINK "zlkb1":"-nowarning" D ^zlkb1
 ZLINK "zlkb2.m":"-NOWARNING" D ^zlkb2
 S $ZCOMPILE="-NOWARNING" ZLINK "zlkb3" D ^zlkb3
 ZLINK "zlkb5":"" D ^zlkb5
 S $ZCOMPILE="" ZLINK "zlkb6.m":"-nowarning","zlkb6":"-NOWARNING" D ^zlkb6
 W $ZSOURCE,"|",$ZCSTATUS,!
 Q
