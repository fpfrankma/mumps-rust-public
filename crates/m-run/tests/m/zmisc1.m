zmisc1 ;
 W $ZL,$ZTRAP="",$L($ZV," ")>3,$ZEOF,$ZA," ",$P($ZV," ")," ",$ZCO("aBc","U"),$ZCO("aBc","L"),! W $ZWRITE("a"_$C(1)_"b"),$ZWRITE("$C(65)_""b""",1),!
 W $ZLENGTH("abc"),$ZASCII("a"),$ZCHAR(66),$ZEXTRACT("abc",2),$ZFIND("abc","b"),$ZPIECE("a^b","^",2),$ZTRANSLATE("ab","a","c"),$ZJUSTIFY(1,3),! W $ZPREVIOUS(A(5)),"|" S A(1)=1 W $ZPREVIOUS(A(5)),$ZDATA(A),!
 W $ZBITCOUNT($ZBITSTR(8,1)),$ZBITLEN($ZBITSTR(9)),$L($ZH," "),$L($H,","),! W $ZMESSAGE(150373850),! W $ZCHSET,$ZPROMPT,!
 Q
