zsh4 ; $reference after trollback, level by level
 W !,"1: " S X=$D(^Q(1)) TS () S X=$D(^Q(2)) TRO  W "R",$R
 W !,"2: " TS () S X=$D(^Q(1)) TS () S X=$D(^Q(2)) TRO -1 W "R",$R TRO  W "R",$R
 W !,"3: " TS () S X=$D(^Q(1)) TS () TRO -1 W "R",$R TRO:$TL  W "R",$R
 W !,"4: " S X=$D(^Q(1)) TS () TC  W "R",$R
 W !,"5: " S X=$D(^Q(1)) TS () W "R",$R TRO
 W !,"6: " S X=$D(^Q(1)) TS () S X=$D(^Q(2)) TRE:$TR<1  W "R",$R TRO
 W !,"7: " S X=$D(^Q(1)) TS ()  W "R",$R S X=$D(^Q(2)) TRE:$TR<1  W "R",$R TRO
 Q
