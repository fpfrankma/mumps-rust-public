//! Routines that come with the engine and are used when no folder of $ZROUTINES has a file of that name. They are not
//! files: $ZSEARCH and ^$ROUTINE do not see them.
use std::collections::HashMap;
use std::sync::Arc;

pub fn routines() -> HashMap<Vec<u8>, Arc<[u8]>> {
    let all: [(&str, &[u8]); 2] =
        [("%PEEKBYNAME", include_bytes!("../../../mlib/_PEEKBYNAME.m")), ("%RSEL", include_bytes!("../../../mlib/_RSEL.m"))];
    all.iter().map(|(n, s)| (n.as_bytes().to_vec(), Arc::from(*s))).collect()
}
