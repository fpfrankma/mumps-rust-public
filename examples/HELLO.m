HELLO ;a routine to try: m --routines examples -run HELLO
 N NAME,I
 S ^PATIENT(1,"NAME")="ADA",^PATIENT(2,"NAME")="GRACE"
 S I="" F  S I=$O(^PATIENT(I)) Q:I=""  W I,?5,^PATIENT(I,"NAME"),!
 Q
