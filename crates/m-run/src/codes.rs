//! Error codes: the value crate's table and the few that only the interpreter needs. Numbers come from asking YottaDB.

pub use m_value::err::codes::*;

m_value::errors! {
    NOTGBL = 150372602, 0, "Expected a global variable name starting with an up-arrow (^): {}";
    TPRESTNESTERR = 150382970, 0, "TP restart signaled while handing error - treated as nested error - Use TROLLBACK in error handler to avoid this";
    INVZCONVERT = 151027978, 0, "Translation supported only between DEC/HEX OR between UTF-8/UTF-16/UTF-16LE/UTF-16BE";
}
