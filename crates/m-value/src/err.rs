//! M errors. `Code` carries the standard's M code where there is one and YottaDB's mnemonic and number.

pub type Res<T> = Result<T, MErr>;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Code {
    /// YottaDB's mnemonic, for example "LVUNDEF".
    pub name: &'static str,
    /// YottaDB's message number, for example 150373850. It appears in $ECODE as Z150373850 and in $ZSTATUS.
    pub num: u32,
    /// Standard code: 6 means ",M6,". 0 means none.
    pub m: u16,
    /// Message text with `!AD` style holes written as `{}`.
    pub text: &'static str,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MErr {
    pub code: Code,
    /// Fills the holes of `code.text`, in order.
    pub args: Vec<Vec<u8>>,
}

impl MErr {
    pub fn new(code: Code) -> MErr { MErr { code, args: vec![] } }
    pub fn with(code: Code, arg: impl Into<Vec<u8>>) -> MErr { MErr { code, args: vec![arg.into()] } }

    /// The message with its holes filled. A hole without an argument stays empty.
    pub fn text(&self) -> Vec<u8> {
        let mut o = vec![];
        let mut args = self.args.iter();
        for (i, part) in self.code.text.split("{}").enumerate() {
            if i > 0 {
                o.extend_from_slice(args.next().map_or(b"", |a| a));
            }
            o.extend_from_slice(part.as_bytes());
        }
        o
    }
    /// What $ECODE gains: ",M6,Z150373850," or, without a standard code, ",Z150373850,".
    pub fn ecode(&self) -> String {
        match self.code.m {
            0 => format!(",Z{},", self.code.num),
            m => format!(",M{m},Z{},", self.code.num),
        }
    }
    /// $ZSTATUS for an error at `place`, such as "LAB+1^ROU".
    pub fn zstatus(&self, place: &[u8]) -> Vec<u8> {
        let head = format!("{},", self.code.num);
        [head.as_bytes(), place, b",%YDB-E-", self.code.name.as_bytes(), b", ", &self.text()].concat()
    }
}

/// The table's entry for a message number, as ZMESSAGE and $ZMESSAGE need it.
pub fn by_num(num: u32) -> Option<Code> { codes::ALL.iter().copied().find(|c| c.num == num) }

/// `errors! { UNDEF = 150373850, 6, "Undefined local variable: {}"; }`. Others may add lines at the end.
#[macro_export]
macro_rules! errors {
    ($($n:ident = $num:expr, $m:expr, $t:expr;)*) => { $(pub const $n: $crate::err::Code = $crate::err::Code { name: stringify!($n), num: $num, m: $m, text: $t };)* pub const ALL: &[$crate::err::Code] = &[$($n),*]; };
}

/// YottaDB's own numbers, texts and standard codes. A few of these are not in every version's manual, so ask
/// `$ZMESSAGE(number)` when in doubt.
pub mod codes {
    crate::errors! {
        // <generated> by tests/gen/gen_err.py from YottaDB
        LVUNDEF = 150373850, 6, "Undefined local variable: {}";
        GVUNDEF = 150372994, 7, "Global variable undefined: {}";
        GVNAKED = 150372946, 1, "Illegal naked global reference";
        DIVZERO = 150373210, 9, "Attempt to divide by zero";
        NUMOFLOW = 150373506, 92, "Numeric overflow";
        NEGFRACPWR = 150376226, 95, "Invalid operation: fractional power of negative number";
        MAXSTRLEN = 150373290, 75, "Maximum string length exceeded";
        STRINGOFLOW = 150373762, 0, "String pool overflow";
        GVSUBOFLOW = 150372986, 0, "Maximum combined length of subscripts exceeded";
        KEY2BIG = 150373178, 0, "Key size ({}) is greater than maximum ({}) for region: {}";
        REC2BIG = 150373602, 75, "Record size ({}) is greater than maximum ({}) for region: {}";
        NULSUBSC = 150373498, 0, "{} Null subscripts are not allowed for database file: {}";
        LVNULLSUBS = 150375938, 0, "Null subscripts not allowed in local variables";
        MAXNRSUBSCRIPTS = 150373282, 0, "Maximum number of subscripts exceeded";
        SUB2LONG = 150375154, 0, "Subscript invalid, too long";
        GVIS = 150372930, 0, "\t\tGlobal variable: {}";
        ROUTINEUNKNOWN = 150373634, 88, "Routine could not be found";
        ZLINKFILE = 150373978, 0, "Error while zlinking \"{}\"";
        ZLMODULE = 150374658, 0, "Object file name does not match module name: {}";
        FILENOTFND = 150374338, 0, "File {} not found";
        ZROSYNTAX = 150374634, 0, "$ZROUTINES syntax error: {}";
        INVOBJ = 150373066, 0, "Cannot ZLINK object file due to unexpected format";
        LOADRUNNING = 150373234, 25, "Cannot ZLINK an active routine {}";
        LABELMISSING = 150373194, 13, "Label referenced but not defined: {}";
        LABELUNKNOWN = 150373202, 13, "Label referenced but not defined";
        LABELNOTFND = 150383506, 13, "GOTO referenced a label that does not exist";
        RTNLABOFF = 150373122, 13, "Label {} and/or offset {} not found in routine {}";
        OFFSETINV = 150375970, 13, "Entry point {}+{} not valid";
        ZPRTLABNOTFND = 150374026, 13, "Label not found in routine";
        LABELONLY = 150374394, 0, "Routine {} was compiled for label-only entry";
        MULTLAB = 150373434, 57, "This label has been previously defined";
        MULTFORMPARM = 150374418, 21, "This formal parameter is multiply defined";
        FALLINTOFLST = 150374442, 11, "Fall-through to a label with formallist is not allowed";
        FMLLSTMISSING = 150374466, 20, "The formal list is absent from a label called with an actual list: {}";
        ACTLSTTOOLONG = 150374474, 58, "More actual parameters than formal parameters: {}";
        MAXACTARG = 150374490, 0, "Maximum number of actual arguments exceeded";
        ACTOFFSET = 150374482, 0, "Actuallist not allowed with offset";
        JOBACTREF = 150379690, 40, "Actual parameter in job command passed by reference";
        NAMEEXPECTED = 150374434, 0, "A local variable name is expected in this context";
        QUITARGUSE = 150374426, 16, "Quit cannot take an argument in this context";
        QUITARGLST = 150374546, 16, "Quit cannot take a list of arguments";
        QUITARGREQD = 150374554, 17, "Quit from an extrinsic must have an argument";
        NOTEXTRINSIC = 150374450, 16, "QUIT/ZHALT does not return to an extrinsic function: argument not allowed";
        SELECTFALSE = 150373698, 4, "No argument to $SELECT was true";
        SELECTSYNTAX = 150375010, 0, "Argument to {} clause is not valid";
        RANDARGNEG = 150373586, 3, "Random number generator argument must be greater than or equal to one";
        JUSTFRACT = 150373170, 0, "Fraction specifier to $JUSTIFY cannot be negative";
        FNUMARG = 150372842, 0, "$FNUMBER format specifier \"{}\" contains an illegal character: \"{}\"";
        FNARGINC = 150372818, 2, "Format specifiers to $FNUMBER are incompatible: \"{}\"";
        FNNAMENEG = 150376002, 0, "Depth argument to $NAME cannot be negative";
        PATCODE = 150373530, 10, "Illegal syntax for pattern";
        PATCLASS = 150373522, 0, "Illegal character class for pattern code";
        PATLIT = 150373538, 0, "Illegal character or unbalanced quotes for pattern literal";
        PATUPPERLIM = 150373562, 10, "Pattern code upper limit is less than lower limit";
        PATMAXLEN = 150373546, 0, "Pattern code exceeds maximum length";
        PATNOTFOUND = 150379754, 0, "Current pattern table has no characters with pattern code {}";
        PATALTER2LARGE = 150376410, 0, "Pattern match alternation exceeded the {} repetition limit on prospective matches";
        PATTABNOTFND = 150376202, 0, "Pattern table {} not found";
        INDEXTRACHARS = 150373010, 0, "Indirection string contains extra trailing characters";
        INDRMAXLEN = 150373026, 0, "Maximum length {} of an indirection argument was exceeded";
        VAREXPECTED = 150373866, 39, "Variable expected in this context";
        EXPR = 150372778, 0, "Expression expected but not found";
        CMD = 150372458, 0, "Command expected but not found";
        INVCMD = 150373050, 0, "Invalid command keyword encountered";
        INVFCN = 150373058, 0, "Invalid function name";
        INVSVN = 150373074, 8, "Invalid special variable name";
        FCNSVNEXPECTED = 150372810, 0, "Function or special variable expected in this context";
        FNOTONSYS = 150375026, 0, "Function or special variable is not supported by this operating system";
        CNOTONSYS = 150374978, 0, "Command is not supported by this operating system";
        SVNEXPECTED = 150381170, 0, "Special variable expected in this context";
        SVNOSET = 150373770, 0, "Cannot SET this special variable";
        SPOREOL = 150373706, 0, "Either a space or an end-of-line was expected but not found";
        LSEXPECTED = 150373250, 0, "A line separator is expected here";
        EQUAL = 150372722, 0, "Equal sign expected but not found";
        COMMA = 150372474, 0, "Comma expected in this context";
        COLON = 150372466, 0, "Colon (:) expected in this context";
        COMMAORRPAREXP = 150372482, 0, "Comma or right parenthesis expected but not found";
        RPARENMISSING = 150373642, 0, "Right parenthesis expected";
        RPARENREQD = 150374114, 0, "\t{}\n\t\t\tRight parenthesis expected";
        LPARENMISSING = 150373242, 0, "Left parenthesis expected";
        LPARENREQD = 150373554, 0, "\t{}\n\t\t\tLeft parenthesis expected";
        RHMISSING = 150373610, 0, "Right-hand side of expression expected";
        PCONDEXPECTED = 150373570, 0, "Post-conditional expression expected but not found";
        LABELEXPECTED = 150373186, 0, "Label expected in this context";
        RTNNAME = 150373650, 0, "Routine name expected here";
        GBLNAME = 150372874, 29, "Either an identifier or a left parenthesis is expected after a ^ in this context";
        LKNAMEXPECTED = 150373218, 0, "An identifier is expected after a ^ in this context";
        LVORDERARG = 150373258, 0, "Argument to local variable $NEXT must be subscripted";
        FOROFLOW = 150372850, 0, "FOR commands nested more than {} deep on a line";
        MAXFORARGS = 150373266, 0, "Maximum number of arguments to a single FOR command exceeded";
        STRUNXEOR = 150372786, 0, "\t{}\n\t\t\tunexpected end of record in string subscript";
        NUMUNXEOR = 150372770, 0, "\t{}\n\t\t\tunexpected end of record in numeric subscript";
        LITNONGRAPH = 150381306, 0, "M standard requires graphics in string literals; found non-printable: $ZCHAR({})";
        SRCLIN = 150373714, 0, "\t{}\n\t{}";
        SRCLOC = 150373722, 0, "\t\tAt column {}, line {}, source module {}";
        SRCNAM = 150375138, 0, "in source module {}";
        TEXTARG = 150373794, 5, "Invalid argument to $TEXT function";
        DLRCUNXEOR = 150375826, 0, "\t{}\n\t\t\tunexpected end of record in $CHAR()/$ZCHAR() subscript";
        DLRCTOOBIG = 150375834, 0, "\t{}\n\t\t\t{} value cannot be greater than 255";
        MAXARGCNT = 150373882, 0, "Maximum number of arguments {} exceeded";
        DEVPARUNK = 150372642, 0, "Deviceparameter unknown";
        DEVPARVALREQ = 150372650, 0, "A value is required for this device parameter";
        DEVPARINAP = 150372586, 0, "Device parameter inappropriate to this command";
        DEVPARPROT = 150372610, 0, "The protection specification is invalid";
        DEVPARMNEG = 150372658, 0, "Deviceparameter must be a positive value";
        DEVPARTOOBIG = 150372634, 0, "String deviceparameter exceeds 255 character limit";
        BLKTOODEEP = 150375586, 0, "Block level too deep";
        DONOBLOCK = 150373346, 0, "Argumentless DO not followed by a block";
        NESTFORMP = 150375594, 0, "Formal parameter list cannot be combined with nested line";
        ORDER2 = 150376010, 0, "Invalid second argument to $ORDER.  Must be -1 or 1.";
        VIEWNOTFOUND = 150374042, 0, "View parameter {} not valid";
        VIEWAMBIG = 150374034, 0, "View parameter {} is ambiguous";
        VIEWFN = 150373778, 0, "View parameter {} is not valid with the $VIEW() function";
        VIEWCMD = 150373810, 0, "View parameter {} is not valid with the VIEW command";
        VIEWARGCNT = 150373898, 0, "View parameter {} has inappropriate number of subparameters";
        VIEWGVN = 150373658, 0, "Invalid global key name used with VIEW/$VIEW(): {}";
        ZDATEFMT = 150373922, 0, "$ZDATE format string contains invalid character";
        ZDATEBADDATE = 150382058, 0, "$ZDATE() date argument {} is less than -365 (the $HOROLOG value for 01-JAN-1840) or greater than 364570088 (the $HOROLOG value for 31-DEC-999999)";
        ZDATEBADTIME = 150382066, 0, "$ZDATE() time argument {} is less than 0 or greater than 86399 (the $HOROLOG value for a second before midnight)";
        INVZSTEP = 150375506, 0, "Invalid ZSTEP qualifier";
        ZPIDBADARG = 150374002, 0, "The tvexpr must be FALSE if last $ZPID() not found";
        ZSHOWBADFUNC = 150375474, 0, "An invalid information code was specified with ZSHOW or $ZJOBEXAM()";
        ZWRSPONE = 150375546, 0, "Subscript patterns in ZWRITE are atomic; Invalid delimiter";
        STACKCRIT = 150373738, 0, "Stack space critical";
        STACKOFLOW = 150373746, 0, "Stack overflow";
        STACKUNDERFLO = 150373754, 0, "Stack underflow";
        MSTACKCRIT = 150376290, 0, "User-specified M stack size critical threshold of {} not appropriate; must be between {} and {}; reverting to {}";
        MEMORY = 150373338, 0, "Central memory exhausted during request for {} bytes from 0x{}";
        RWARG = 150373674, 0, "This is not a legal argument for a READ command";
        IONOTOPEN = 150373090, 0, "Attempt to USE an I/O device which has not been opened";
        IOEOF = 150373082, 0, "Attempt to read past an end-of-file";
        NOTTOEOFONPUT = 150373482, 0, "Not positioned to EOF on write (sequential organization only)";
        DEVOPENFAIL = 150379354, 0, "Error opening {}";
        IOERROR = 150381546, 0, "Error occured while doing {} in {} operation -- called from module {} at line {}";
        DEVICEREADONLY = 150373618, 62, "Cannot write to read-only device";
        RMWIDTHPOS = 150375962, 72, "File record size or width must be greater than zero";
        RMWIDTHTOOBIG = 150376194, 72, "File record size or width too big";
        RDFLTOOSHORT = 150375298, 18, "Length specified for fixed length read less than or equal to zero";
        RDFLTOOLONG = 150377474, 0, "Length specified for fixed length read exceeds the maximum string size";
        INVCTLMNE = 150376986, 0, "Invalid control mnemonics";
        CTLMNEXPECTED = 150375898, 0, "Control mnemonic is expected in this context";
        CTLMNEMAXLEN = 150375890, 0, "The maximum length of a control mnemonic has been exceeded";
        INVMNEMCSPC = 150379794, 35, "Unsupported mnemonicspace {}";
        NOPRINCIO = 150376330, 0, "Unable to {} principal device: {} at {} due to: {}";
        TTINVFILTER = 150375250, 0, "Invalid FILTER argument";
        DEVNOTIMP = 150376402, 0, "{} device not implemented on in this environment";
        DIRACCESS = 150375074, 0, "Do not have full access to directory for temporary files: {}";
        FILEOPENFAIL = 150377690, 0, "Failed to open file {}";
        GTMEISDIR = 150382866, 0, "{} : Is a directory";
        SYSCALL = 150377722, 0, "Error received from system call {} -- called from module {} at line {}";
        DELIMSIZNA = 150376978, 0, "Delimiter size is not appropriate";
        DELIMWIDTH = 150379722, 0, "Delimiter length {} exceeds device width {}";
        SOCKNOTFND = 150377418, 0, "Socket {} not found";
        CURRSOCKOFR = 150377426, 0, "Current socket of index {} is out of range.  There are only {} sockets.";
        NOSOCKETINDEV = 150379162, 0, "There is no socket in the current socket device";
        ZFF2MANY = 150379706, 0, "Number of characters specified for ZFF deviceparameter ({}) is more than the maximum allowed ({})";
        TERMWRITE = 150375922, 0, "Error writing to terminal";
        TLVLZERO = 150376058, 44, "Transaction is not in progress";
        TRESTNOT = 150376066, 27, "Cannot TRESTART, transaction is not restartable";
        TPLOCK = 150376074, 41, "Cannot release LOCK(s) held prior to current TSTART";
        TPQUIT = 150376082, 42, "Cannot QUIT out of a routine with an active transaction";
        TPFAIL = 150376090, 0, "Transaction COMMIT failed.";
        TPRETRY = 150376098, 0, "Restart transaction from non-concurrency DB failure";
        TPTOODEEP = 150376106, 0, "$TLEVEL cannot exceed {}";
        TPTIMEOUT = 150377322, 0, "Transaction timeout";
        TPNOTACID = 150378866, 0, "{} at {} violates ACID properties of a TRANSACTION and could exceed {} seconds; $TRESTART = {} and indefinite RESTARTs may occur";
        TRANSNOSTART = 150372834, 44, "ZTCOMMIT(s) issued without corresponding ZTSTART(s)";
        TRANS2BIG = 150376146, 0, "Transaction exceeded available buffer space for region {}";
        TROLLBK2DEEP = 150377738, 0, "Intended rollback({}) deeper than the current $tlevel({})";
        INVROLLBKLVL = 150377746, 0, "Rollback level ({}) not less than current $TLEVEL({}).  Can't rollback.";
        TSTRTPARM = 150376034, 0, "Error parsing TSTART qualifier";
        TPRESTART = 150376594, 0, "Database {}; code: {}; blk: 0x{} in glbl: ^{}; pvtmods: {}, blkmods: {}, blklvl: {}, type: {}, readset: {}, writeset: {}, local_tn: 0x{}, zpos: {}";
        TRESTLOC = 150377050, 0, "Transaction start: {}, Transaction failure: {}";
        BADLOCKNEST = 150375490, 0, "Unsupported nesting of LOCK commands";
        LOCKINCR2HIGH = 150382818, 0, "Attempt to increment a LOCK more than {} times";
        LOCKSUB2LONG = 150382618, 0, "Following subscript is {} bytes long which exceeds 255 byte limit.";
        ERRWZTRAP = 150372762, 0, "Error while processing $ZTRAP";
        ERRWETRAP = 150379578, 0, "Error while processing $ETRAP";
        ERRWEXC = 150372738, 0, "Error while processing exception string";
        ERRWIOEXC = 150372746, 0, "Error while processing I/O exception string";
        ERRWZBRK = 150372754, 0, "Error while processing ZBREAK action string";
        ERRWZINTR = 150379874, 0, "Error while processing $ZINTERRUPT";
        NOEXCNOZTRAP = 150374162, 0, "Neither an exception nor a Ztrap is specified";
        INVECODEVAL = 150379498, 101, "Invalid value for $ECODE ({})";
        SETECODE = 150379506, 0, "Non-empty value assigned to $ECODE (user-defined error trap)";
        INVSTACODE = 150379514, 0, "Invalid value for second parameter of $STACK ({})";
        SETZDIR = 150379682, 0, "Cannot change working directory to {}";
        SETEXTRENV = 150382954, 0, "Database files are missing or Instance is frozen; supply the database files, wait for the freeze to lift or define ydb_extract_nocol/gtm_extract_nocol to extract possibly incorrect collation";
        REPEATERROR = 150379522, 0, "Repeat previous error";
        SETINTRIGONLY = 150381642, 0, "ISV {} cannot be modified outside of the trigger environment";
        SETINSETTRIGONLY = 150381906, 0, "ISV {} can only be modified in a 'SET' type trigger";
        MERGEDESC = 150379322, 19, "MERGE operation not possible. {} is a descendant of {}.";
        MERGEINCOMPL = 150379330, 0, "Error encountered during MERGE; operation may be incomplete";
        NOCANONICNAME = 150379530, 90, "Value is not a canonic name ({})";
        NOSUBSCRIPT = 150379538, 0, "No such subscript found ({})";
        ZGOTOLTZERO = 150373962, 0, "Cannot ZGOTO a level less than zero";
        ZGOTOTOOBIG = 150373970, 0, "Cannot ZGOTO a level greater than present level";
        ZGOTOINVLVL = 150381730, 0, "ZGOTO in a trigger running in {} cannot ZGOTO level {}";
        INVBITLEN = 150376154, 0, "Invalid size of the bit string";
        INVBITSTR = 150376162, 0, "Invalid bit string";
        INVBITPOS = 150376170, 0, "Invalid position in the bit string";
        PARFILSPC = 150373514, 0, "Parameter: {}  file specification: {}";
        ZTRIGINVACT = 150381762, 0, "Missing or invalid parameter in position {} given to $ZTRIGGER()";
        BADCHAR = 150381066, 0, "$ZCHAR({}) is not a valid character in the {} encoding form";
        BADCHSET = 150381050, 0, "{} is not a valid character mapping in this context";
        COLLATIONUNDEF = 150376282, 0, "Collation type {} is not defined";
        SYSTEMVALUE = 150379546, 0, "Invalid value for $SYSTEM ({})";
        SVNONEW = 150381178, 0, "Cannot NEW this special variable";
        BADCASECODE = 150381058, 0, "{} is not a valid case conversion code";
        BADJPIPARAM = 150372386, 0, "{} is not a legal parameter for $ZGETJPI()";
        GVINVALID = 150372626, 0, "\t{}\n\t\t\tInvalid global name";
        QUITALSINV = 150381778, 0, "QUIT * return when the extrinsic was not invoked with SET *";
        TRESTMAX = 150381866, 0, "TRESTART not allowed in a final TP retry more than once";
        JOBFAIL = 150373114, 0, "JOB command failure";
        JOBPARUNK = 150373154, 0, "Job parameter unknown";
        JOBPARVALREQ = 150373162, 0, "A value is required for this job parameter";
        JOBPARNOVAL = 150373130, 0, "This job parameter cannot take a value";
        JOBPARNUM = 150373138, 0, "The value of this job parameter must be an integer";
        JOBPARSTR = 150373146, 0, "The value of this job parameter must be a string";
        JOBPARTOOLONG = 150375978, 0, "Total parameter length is too long for job command";
        JOBSETUP = 150378714, 0, "Error receiving {} from parent process";
        JOBINTRRQST = 150379866, 0, "Job interrupt requested";
        JOBINTRRETHROW = 150380274, 0, "Job interrupt redelivered";
        ZINTRECURSEIO = 150381194, 0, "Attempt to do IO to the active device in $ZINTERRUPT";
        CTRLC = 150372506, 0, "CTRL_C encountered";
        CTRLY = 150372514, 0, "User interrupt encountered";
        CTRAP = 150372498, 0, "Character trap $C({}) encountered";
        BREAK = 150372410, 0, "Break instruction encountered";
        FORCEDHALT = 150374362, 0, "Image HALTed by MUPIP STOP";
        KILLBYSIG = 150377786, 0, "{} process {} has been killed by a signal {}";
        ZGBLDIRACC = 150374122, 26, "Cannot access global directory {}{}{}.";
        GDINVALID = 150374514, 0, "Unrecognized Global Directory file format: {}, expected label: {}, found: {}";
        DBFILERR = 150372546, 0, "Error with database file {}";
        DBOPNERR = 150372562, 0, "Error opening database file {}";
        DBPRIVERR = 150373594, 0, "No privilege for attempted update operation for file: {}";
        DBRDONLY = 150377034, 0, "Database file {} read only";
        GBLOFLOW = 150372882, 0, "Database file {} is full";
        ZATTACHERR = 150373914, 0, "Error attaching to \"{}\"";
        ZEDFILSPEC = 150373930, 0, "Illegal ZEDIT file specification: {}";
        COLLTYPVERSION = 150375930, 0, "Collation type {}, version {} mismatch";
        ZCRTENOTF = 150374306, 0, "External call routine {} not found";
        ZCINPUTREQ = 150374274, 0, "External call: Required input argument missing";
        ZCCONMSMTCH = 150374234, 58, "External call: Too many input arguments";
        ZCARGMSMTCH = 150374226, 58, "External call: Actual argument count, {}, is greater than formal argument count, {}";
        EXTGBLDEL = 150374138, 0, "Invalid delimiter for extended global syntax";
        GVNAKEDEXTNM = 150374130, 0, "Cannot reference different global directory in a naked reference";
        UNIMPLOP = 150373858, 0, "Unimplemented construct encountered";
        TMPSTOREMAX = 150373802, 0, "Maximum space for temporary values exceeded";
        TEXT = 150375538, 0, "{}";
        ALIASEXPECTED = 150381370, 0, "Alias or alias container variable expected in this context";
        DZWRNOPAREN = 150381386, 0, "$ZWRTACxxx is not allowed inside a parenthesized SET target";
        ZCALLTABLE = 150374218, 0, "External call Table format error";
        BOOLSIDEFFECT = 150381930, 0, "Extrinsic ($$), External call ($&) or $INCREMENT() with potential side effects in Boolean expression";
        SIDEEFFECTEVAL = 150382914, 0, "Extrinsic ($$), External call ($&) or $INCREMENT() with potential side effects in actuallist, function arguments, non-Boolean binary operands or subscripts";
        LOCKTIMINGINTP = 150383874, 0, "A LOCK at {} within a TP transaction is waiting in a final TP retry, which may lead to a general response gap";
        DUPTOKEN = 150372530, 0, "Token 0x{} is duplicate in the journal file {} for database {}";
        DUPTN = 150377042, 0, "Duplicate transaction found [TN = 0x{}] at offset 0x{} in journal file {}";
        INVDBGLVL = 150377986, 0, "Invalid non-numeric debug level specified {} in (VMS) logical name or (UNIX) environment variable {}";
        STRNOTVALID = 150379562, 0, "Error: cannot convert {} value to valid value";
        TRIGNAMENF = 150376042, 0, "Trigger name {} not found with the current default global directory";
        INVSTRLEN = 150375522, 0, "Invalid string length {}: max {}";
        RUNPARAMERR = 150375994, 0, "Error accessing parameter for run command";
        ISOLATIONSTSCHN = 150377546, 0, "Error changing NOISOLATION status for global ^{} within a TP transaction from {} to {}";
        MAXTRIGNEST = 150381650, 0, "Maximum trigger nesting level ({}) exceeded";
        RESTRICTEDOP = 150384210, 0, "Attempt to perform a restricted operation: {}";
        ZTIMEOUT = 150384410, 0, "Time expired";
        ZLINKBYPASS = 150381874, 0, "ZLINK of {} bypassed - Identical routine already linked";
        NONUTF8LOCALE = 150381082, 0, "Locale has character encoding ({}) which is not compatible with UTF-8 character set";
        NOEDITOR = 150383530, 0, "Can't find an executable editor: {}";
        LCKSTIMOUT = 150375882, 0, "DAL timed LOCK request expired";
        TIMEROVFL = 150376522, 0, "Timer overflow; interval probably too large";
        ZTWORMHOLE2BIG = 150381674, 0, "String length of {} bytes exceeds maximum length of {} bytes for $ZTWORMHOLE";
        FILENAMETOOLONG = 150379978, 0, "File name too long";
        ZFILENMTOOLONG = 150373938, 75, "{} is longer than 255 characters";
        ZFILKEYBAD = 150373946, 0, "{} is not a legal keyword for $ZFILE()";
        ZPARSETYPE = 150373986, 0, "Illegal TYPE argument to $ZPARSE(): {}";
        ZPARSFLDBAD = 150373994, 0, "Illegal $ZPARSE() field parameter: {}";
        ZSRCHSTRMCT = 150374074, 0, "Search stream identifier out of range";
        INVSPECREC = 150374058, 0, "{} Invalid global modifier record";
        // </generated>
        GBLEXPECTED = 150381882, 0, "Global variable reference expected in this context";
        NOALIASLIST = 150381362, 0, "Parenthetical lists of multiple arguments cannot have a preceding alias introducer or include alias (*) forms";
        ZSTEPARG = 150375514, 0, "ZSTEP argument expected";
        DEVPARPARSE = 151028042, 0, "Error parsing device parameter specification";
        FCHARMAXARGS = 150372802, 0, "Argument count of $CHAR function exceeded the maximum of 255";
        QUERY2 = 151027722, 0, "Invalid second argument to $QUERY. Must be -1 or 1.";
        INVZCONVERT = 151027978, 0, "Translation supported only between DEC/HEX OR between UTF-8/UTF-16/UTF-16LE/UTF-16BE";
    }
    /// YottaDB's name for it is LVUNDEF.
    pub const UNDEF: crate::err::Code = LVUNDEF;
}
