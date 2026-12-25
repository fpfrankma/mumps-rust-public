zdate2 ;
 N X,Y F X="$ZD(1)","$ZD(67928,""YYYY-MM-DD 24:60:SS AM"")","$ZD(""67928,46535"",""DAY MON DD, YEAR 12:60:SS AM"")","$ZD(""0,3600"",""24:60"")","$ZD(67928,1)","$ZD(67928,""YYYYYY.DD"")","$ZD("""")","$ZD(67928,""MONTH"")","$ZD(-1)" D T
 F X="$ZCO(""abC"",""U"")","$ZCO(""abC"",""L"")","$ZCO(""ab cD ef"",""T"")","$ZCO(""ff"",""HEX"",""DEC"")","$ZCO(255,""DEC"",""HEX"")","$ZCO(""abc"",""q"")","$ZCO(""a"",""UTF-8"",""M"")","$ZCO(-1,""DEC"",""HEX"")" D T
 F X="$ZPARSE(""a.m"",""NAME"")","$ZPARSE(""/x/y/a.m"",""NAME"")","$ZPARSE(""/x/y/a.m"",""TYPE"")","$ZPARSE(""/x/y/a.m"",""DIRECTORY"")","$ZPARSE(""nope/q.z"")","$ZPARSE(""/tmp/q"","""","".DAT"")","$ZPARSE(""/tmp/q"","""",""/a/b.DAT"")","$ZPARSE(""/tmp/q.*"")","$ZPARSE("""")","$ZPARSE(""/tmp/../dev/x.y"")","$ZPARSE(""a.m"",""NODE"")" D T
 F X="$ZM(150373850)","$ZM(1)","$ZM(150372778)","$ZM(150379666)","$ZTRNLNM(""HOME"")","$ZTRNLNM(""NOPE"")","$ZTRNLNM(""NOPE"","""","""","""","""",""VALUE"")","$ZTRNLNM(""HOME"","""",0,"""",""FULL"")" D T
 F X="$ZGETJPI($J,""ISPROCALIVE"")","$ZGETJPI(0,""ISPROCALIVE"")","$ZGETJPI(99999999,""ISPROCALIVE"")","$ZGETJPI(0,""CPUTIM"")<9999","$ZGETJPI(0,""BAD"")" D T
 F X="$ZWRITE($C(1)_""a""""b"")","$ZWRITE(12)","$ZWRITE(""12"")","$ZWRITE(""01"")","$ZWRITE(""$C(1)_""""a"""""",1)","$ZWRITE("""")","$ZWRITE($C(200,127,31,32))" D T
 F X="$ZCOLLATE(""A"",0)","$ZATRANSFORM(""A"",0)","$ZCOLLATE(1,0,1)" D T
 F X="$ZBITSTR(10,1)","$ZBITLEN($ZBITSTR(10,1))","$ZBITCOUNT($ZBITSTR(10,1))","$ZBITGET($ZBITSET($ZBITSTR(10),3,1),3)","$ZBITFIND($ZBITSET($ZBITSTR(10),3,1),1)","$ZBITFIND($ZBITSET($ZBITSTR(10),3,1),1,4)","$ZBITFIND($ZBITSTR(10,1),0)","$ZBITNOT($ZBITSTR(10,1))","$ZBITAND($ZBITSTR(10,1),$ZBITSTR(5,1))","$ZBITOR($ZBITSTR(10,1),$ZBITSTR(5,1))","$ZBITXOR($ZBITSTR(10,1),$ZBITSTR(5,1))","$ZBITGET(""a"",1)","$ZBITGET($ZBITSTR(3),4)","$ZBITSTR(0)" D T
 F X="$V(""GVNEXT"",""DEFAULT"")","$V(""GVFIRST"")","$V(""RTNNEXT"","""")]""""","$V(""UNDEF"")","$V(""LV_REF"")","$V(""PID"")","$V(""FULL_BOOLEAN"")","$V(""ZDATE_FORM"")","$V(""LVNULLSUBS"")","$V(""JOBPID"")","$V(""PATCODE"")","$V(""YDIRTREE"")","$V(""NOISOLATION"",""^A"")","$V(""TRANSACTIONID"")","$V(""LABELS"")","$V(""TOTALBLOCKS"",""DEFAULT"")","$V(""BLOCK_SIZE"",""DEFAULT"")","$V(""STATSHARE"")","$V(""SPSIZE"")]""""","$V(""ENV"",""HOME"")" D T
 Q
T W X," = " N $ET S $ET="W ""ERR "",$P($ZS,"","",3,9),! S $EC=""""" X "S Y="_X ZWR Y Q
