rsel1 ; the utility that VistA's setup calls
 D SILENT^%RSEL("rsel1") W %ZR,$D(%ZR("rsel1")),!
 D SILENT^%RSEL("nosuchname*") W %ZR,!
 D SILENT^%RSEL("%RSEL") W %ZR,"|",$ZSEARCH("*RSEL*"),"|",!
 Q
