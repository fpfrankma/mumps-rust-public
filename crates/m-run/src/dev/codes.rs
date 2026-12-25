//! Device errors. Numbers and texts come from asking YottaDB ($ZMESSAGE), M codes from its $ECODE.

m_value::errors! {
    CTRAP = 150372498, 0, "Character trap $C({}) encountered";
    CTRLC = 150372506, 0, "CTRL_C encountered";
    CURRSOCKOFR = 150377426, 0, "Current socket of index {} is out of range.  There are only {} sockets.";
    DELIMSIZNA = 150376978, 0, "Delimiter size is not appropriate";
    DEVICEREADONLY = 150373618, 62, "Cannot write to read-only device";
    DEVICEWRITEONLY = 150382042, 0, "Cannot read from a write-only device";
    DEVOPENFAIL = 150379354, 0, "Error opening {}{}";
    DEVPARINAP = 150372586, 0, "Device parameter inappropriate to this command";
    DEVPARMNEG = 150372658, 0, "Deviceparameter must be a positive value";
    DEVPARMTOOSMALL = 150383170, 0, "Deviceparameter must be greater than zero (0)";
    DEVPARPARSE = 151028042, 0, "Error parsing device parameter specification";
    DEVPARPROT = 150372610, 0, "The protection specification is invalid";
    DEVPARUNK = 150372642, 0, "Deviceparameter unknown";
    DEVPARVALREQ = 150372650, 0, "A value is required for this device parameter";
    GETADDRINFO = 150383114, 0, "Error in getting address info,%YDB-I-TEXT, Name or service not known";
    INVADDRSPEC = 150376346, 0, "Invalid IP address specification";
    INVCTLMNE = 150376986, 0, "Invalid control mnemonics";
    INVMNEMCSPC = 150379794, 35, "Unsupported mnemonicspace {}";
    IOEOF = 150373082, 0, "Attempt to read past an end-of-file";
    IONOTOPEN = 150373090, 0, "Attempt to USE an I/O device which has not been opened";
    INVPORTSPEC = 150376338, 0, "Invalid port specification";
    LISTENPASSBND = 150377442, 76, "Controlmnemonic LISTEN can be applied to PASSIVE socket in the state BOUND only";
    LOCALSOCKREQ = 150378858, 0, "LOCAL socket required";
    NOSOCKETINDEV = 150379162, 0, "There is no socket in the current socket device";
    PROTNOTSUP = 150376970, 0, "Protocol {} not supported";
    RDFLTOOLONG = 150377474, 0, "Length specified for fixed length read exceeds the maximum string size";
    RDFLTOOSHORT = 150375298, 0, "Length specified for fixed length read less than or equal to zero";
    RMWIDTHPOS = 150375962, 72, "File record size or width must be greater than zero";
    RMWIDTHTOOBIG = 150376194, 72, "File record size or width too big";
    SDSEEKERR = 150378850, 0, "Sequential device seek error - {}";
    SOCKACPT = 150376378, 0, "Error accepting socket connection";
    SOCKETEXIST = 150377434, 79, "Socket {} already exists";
    SOCKINIT = 150376386, 0, "Error initializing socket: (errno == {}) {}";
    SOCKMAX = 150381146, 0, "Attempt to exceed maximum sockets ({}) for the SOCKET device";
    SOCKNOTFND = 150377418, 0, "Socket {} not found";
    SOCKWAITARG = 150384682, 0, "{} argument to WRITE /WAIT {}";
    SOCKWRITE = 150376602, 0, "Write to a socket failed{}";
    TERMHANGUP = 150384594, 0, "Terminal has disconnected";
    TLSDLLNOOPEN = 150383250, 0, "Failed to load YottaDB TLS/SSL library for secure communication";
    TTINVFILTER = 150375250, 0, "Invalid FILTER argument";
    ZPARSETYPE = 150373986, 0, "Illegal TYPE argument to $ZPARSE(): {}";
    ZPARSFLDBAD = 150373994, 0, "Illegal $ZPARSE() field parameter: {}";
    ZSOCKETATTR = 150383386, 0, "Attribute \"{}\" invalid for $ZSOCKET function";
    ZSOCKETNOTSOCK = 150383394, 0, "$ZSOCKET function called but device is not a socket";
    ZSRCHSTRMCT = 150374074, 0, "Search stream identifier out of range";
}

use m_value::{Code, MErr};
use std::io::{Error, ErrorKind};

/// Operating system errors carry the Linux number and text on every system: `ENO2` is reported as `%SYSTEM-E-ENO2`.
macro_rules! errno {
    ($($n:literal $name:literal $t:literal;)*) => { const ERRNO: &[Code] = &[$(Code { name: $name, num: $n, m: 0, text: $t }),*]; };
}
errno! {
    1 "ENO1" "Operation not permitted"; 2 "ENO2" "No such file or directory"; 5 "ENO5" "Input/output error";
    6 "ENO6" "No such device or address"; 9 "ENO9" "Bad file descriptor"; 11 "ENO11" "Resource temporarily unavailable";
    12 "ENO12" "Cannot allocate memory"; 13 "ENO13" "Permission denied"; 16 "ENO16" "Device or resource busy";
    17 "ENO17" "File exists"; 18 "ENO18" "Invalid cross-device link"; 20 "ENO20" "Not a directory"; 21 "ENO21" "Is a directory";
    22 "ENO22" "Invalid argument"; 24 "ENO24" "Too many open files"; 26 "ENO26" "Text file busy"; 27 "ENO27" "File too large";
    28 "ENO28" "No space left on device"; 29 "ENO29" "Illegal seek"; 30 "ENO30" "Read-only file system"; 32 "ENO32" "Broken pipe";
    36 "ENO36" "File name too long"; 39 "ENO39" "Directory not empty"; 97 "ENO97" "Address family not supported by protocol";
    98 "ENO98" "Address already in use"; 99 "ENO99" "Cannot assign requested address"; 101 "ENO101" "Network is unreachable";
    103 "ENO103" "Software caused connection abort"; 104 "ENO104" "Connection reset by peer";
    107 "ENO107" "Transport endpoint is not connected"; 110 "ENO110" "Connection timed out"; 111 "ENO111" "Connection refused";
    113 "ENO113" "No route to host";
}

/// The system error with that number, for ZMESSAGE.
pub fn system(n: i64) -> Option<Code> { ERRNO.iter().find(|c| c.num as i64 == n).copied() }

pub fn errno(e: &Error) -> Code {
    let n = match e.kind() {
        ErrorKind::NotFound => 2,
        ErrorKind::PermissionDenied => 13,
        ErrorKind::AlreadyExists => 17,
        ErrorKind::NotADirectory => 20,
        ErrorKind::IsADirectory => 21,
        ErrorKind::InvalidInput => 22,
        ErrorKind::StorageFull => 28,
        ErrorKind::ReadOnlyFilesystem => 30,
        ErrorKind::BrokenPipe => 32,
        ErrorKind::DirectoryNotEmpty => 39,
        ErrorKind::AddrInUse => 98,
        ErrorKind::AddrNotAvailable => 99,
        ErrorKind::NetworkUnreachable => 101,
        ErrorKind::ConnectionAborted => 103,
        ErrorKind::ConnectionReset => 104,
        ErrorKind::NotConnected => 107,
        ErrorKind::TimedOut => 110,
        ErrorKind::ConnectionRefused => 111,
        ErrorKind::HostUnreachable => 113,
        // Raw numbers are only Linux's own on Unix.
        _ if cfg!(unix) => e.raw_os_error().unwrap_or(5) as u32,
        _ => 5,
    };
    ERRNO.iter().find(|c| c.num == n).copied().unwrap_or(ERRNO[2])
}

pub fn sys(e: &Error) -> MErr { MErr::new(errno(e)) }

/// IOEOF as a socket reports it, with the reason chained to it.
pub const IOEOFSOCKET: Code = Code { name: "IOEOF", num: IOEOF.num, m: 0, text: "Attempt to read past an end-of-file,%YDB-I-TEXT, Connection reset by peer" };
/// The job could not get its folder or its files: what went wrong, then the system's name and text for it.
pub const JOBFAIL: Code = Code { name: "JOBFAIL", num: 150373114, m: 0, text: "JOB command failure,%YDB-I-TEXT, Job error{},%SYSTEM-E-{}, {}" };
/// Writing to a PIPE after WRITE /EOF.
pub const EBADF: Code = Code { name: "ENO9", num: 9, m: 0, text: "Bad file descriptor" };
/// Writing to a process that has ended.
pub const EPIPE: Code = Code { name: "ENO32", num: 32, m: 0, text: "Broken pipe" };

/// DEVOPENFAIL with the system's reason.
pub fn open_fail(dev: &[u8], e: &Error) -> MErr {
    let c = errno(e);
    if c.num == 21 { return open_why(dev, "%YDB-E-GTMEISDIR", &[dev, b" : Is a directory"].concat()) }
    open_why(dev, &format!("%SYSTEM-E-{}", c.name), c.text.as_bytes())
}

pub fn open_why(dev: &[u8], who: &str, text: &[u8]) -> MErr {
    MErr { code: DEVOPENFAIL, args: vec![dev.to_vec(), [b",", who.as_bytes(), b", ", text].concat()] }
}
