zconv1 N $ET S $ET="W $P($ZS,"","",2,9),! S $EC="""""
 W $ZCO("abC1","U"),$ZCO("ABc","L"),$ZCONVERT("ab cD-ef.gh_ij1kl","T"),$ZCO("x","u"),!
 F X=0,1,10,15,16,255,256,4095,"12abc",123456789012 W $ZCO(X,"DEC","HEX")," "
 W ! F X=0,"A","ff","FF",100,"" W $ZCO(X,"HEX","DEC")," "
 W ! D B Q
B W $ZCO("a","UTF-8","M") Q
