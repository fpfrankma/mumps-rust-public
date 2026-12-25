longnam1 ;
 S abcdefghijklmnopqrstuvwxyz01234=1,abcdefghijklmnopqrstuvwxyz01234567=2 W abcdefghijklmnopqrstuvwxyz01234,!
 S ^abcdefghijklmnopqrstuvwxyz0123456=3 W ^abcdefghijklmnopqrstuvwxyz01234,$O(^a),!
 D abcdefghijklmnopqrstuvwxyz0123499,0,01,1:0,%x("p")
 D 007 S %=1,%1=2,a=3,A=4 ZWR %,%1,a,A
 Q
abcdefghijklmnopqrstuvwxyz01234 W "long",! Q
0 W "zero",! Q
01 W "zero one",! Q
1 W "one",! Q
007	W "tab",! Q
%x(p) ; comment
	;
	 W p,! Q
