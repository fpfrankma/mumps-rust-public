ZZUSER ;a user to test sign-on with: D ^ZZUSER, then the access code and the verify code, one per line
 N A,V,H S U="^" R !,"access: ",A,!,"verify: ",V,!
 S H=$$EN^XUSHSH(A),$P(^VA(200,1,0),U,3)=H,^VA(200,"A",H,1)=+$H,^VA(200,1,.1)=+$H_U_$$EN^XUSHSH(V)
 S ($P(^VA(200,1,0),U,7),$P(^VA(200,1,0),U,13))="",$P(^VA(200,1,1.1),U)=$$NOW^XLFDT ;it was switched off: "inactive for too long"
 S $P(^VA(200,1,0),U,4)="@",$P(^VA(200,1,200),U,10)=600,$P(^VA(200,1,201),U)=$O(^DIC(19,"B","EVE",0))
 W "user 1 is ",$P(^VA(200,1,0),U),! Q
