//! Several programs on one database. What M code sees is what YottaDB does with several processes; it was asked about the ends of
//! processes (NOTES-dev.md).

mod common;
use common::{finish, soon, Folder, Server, EXE};

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Output, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const LONG: Duration = Duration::from_secs(30);

fn m(db: &Path, dir: &Path) -> Command {
    let mut c = Command::new(EXE);
    c.arg("--db").arg(db).current_dir(dir).env_remove("M_PROMPT").env_remove("M_MESSAGES").stdin(Stdio::null());
    c
}
/// Runs a routine to its end.
fn run(db: &Path, dir: &Path, entry: &str) -> Output { m(db, dir).args(["-run", entry]).output().unwrap() }
fn text(o: &Output) -> String { String::from_utf8_lossy(&o.stdout).replace('\r', "") }
fn errors(o: &Output) -> String { String::from_utf8_lossy(&o.stderr).into_owned() }

/// A folder with a database and one with routines.
struct Place { d: Folder }
impl Place {
    fn new(routines: &[(&str, &str)]) -> Place {
        let d = Folder::new();
        for (n, t) in routines { std::fs::write(d.0.join(format!("{n}.m")), t).unwrap() }
        Place { d }
    }
    fn db(&self) -> PathBuf { self.d.0.join("db") }
    fn run(&self, entry: &str) -> Output { run(&self.db(), &self.d.0, entry) }
    fn talk(&self) -> Talk { Talk::new(m(&self.db(), &self.d.0)) }
    fn server(&self) -> Server { Server::new(&self.db()) }
}

/// A program in direct mode that is told line by line what to do.
struct Talk { p: Child, keys: Option<ChildStdin>, seen: Arc<Mutex<Vec<u8>>>, from: usize }
impl Talk {
    fn new(mut c: Command) -> Talk {
        let mut p = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let seen = Arc::new(Mutex::new(vec![]));
        for mut r in [Box::new(p.stdout.take().unwrap()) as Box<dyn Read + Send>, Box::new(p.stderr.take().unwrap())] {
            let seen = seen.clone();
            std::thread::spawn(move || {
                let mut b = [0; 4096];
                while let Ok(n @ 1..) = r.read(&mut b) { seen.lock().unwrap().extend_from_slice(&b[..n]) }
            });
        }
        Talk { keys: p.stdin.take(), p, seen, from: 0 }
    }
    fn say(&mut self, l: &str) -> &mut Talk {
        self.from = self.seen.lock().unwrap().len();
        let k = self.keys.as_mut().unwrap();
        k.write_all(format!("{l}\n").as_bytes()).and_then(|_| k.flush()).unwrap();
        self
    }
    fn since(&self) -> String { String::from_utf8_lossy(&self.seen.lock().unwrap()[self.from..]).into_owned() }
    /// Waits for a text after the last line said.
    fn hear(&mut self, w: &str) -> &mut Talk {
        assert!(soon(|| self.since().contains(w)), "no {w:?} but {:?}", self.since());
        self
    }
    fn kill(&mut self) { self.p.kill().unwrap(); self.p.wait().unwrap(); }
    /// Ends the input, and gives the exit code.
    fn end(mut self) -> i32 { drop(self.keys.take()); finish(&mut self.p, LONG) }
}
impl Drop for Talk { fn drop(&mut self) { let _ = self.p.kill(); let _ = self.p.wait(); } }

#[test]
fn globals() {
    let p = Place::new(&[("P", "P W $G(^A,\"none\"),! S ^A=$G(^A)+1,^A(\"x\",$J)=$ZCMDLINE Q\n")]);
    // Alone, one after the other.
    assert_eq!(text(&p.run("P")), "none\n");
    assert_eq!(text(&p.run("P")), "1\n");
    // The first in direct mode, the other as its guest, both ways.
    let mut a = p.talk();
    a.say("W ^A,\"!\"").hear("2!");
    assert_eq!(text(&p.run("P")), "2\n");
    a.say("W ^A,\"!\"").hear("3!").say("S ^A=7 W \"ok!\"").hear("ok!");
    assert_eq!(text(&p.run("P")), "7\n");
    assert_eq!(a.end(), 0);
    // And with nobody else again.
    assert_eq!(text(&p.run("P")), "8\n");
}

#[test]
fn locks() {
    let p = Place::new(&[]);
    let _s = p.server();
    let (mut a, mut b) = (p.talk(), p.talk());
    a.say("L +^X(1) W \"has it!\"").hear("has it!");
    b.say("L +^X(1):0 W $T,\"!\"").hear("0!");
    b.say("S T=$ZUT L +^X(1):1 W $T,\" \",$ZUT-T>900000,\"!\"").hear("0 1!");
    b.say("L +^X(2):0 W $T,\"!\"").hear("1!");
    b.say("L +^X(1) W \"now \",$G(^Y),\"!\"");
    std::thread::sleep(Duration::from_millis(200));
    assert!(!b.since().contains("now"));
    a.say("S ^Y=5 L -^X(1) W \"gone!\"").hear("gone!");
    b.hear("now 5!");
    // The end of a program frees what it holds.
    a.say("L +^X(1):0 W $T,\"!\"").hear("0!").say("L +^X(1) W \"mine!\"");
    assert_eq!(b.end(), 0);
    a.hear("mine!");
}

#[test]
fn transactions() {
    let p = Place::new(&[]);
    let _s = p.server();
    let (mut a, mut b) = (p.talk(), p.talk());
    a.say("TS  S ^X=1 W $TL,\"!\"").hear("1!");
    b.say("W $D(^X),\"!\"").hear("0!");
    a.say("TC  W $TL,\"!\"").hear("0!");
    b.say("W $G(^X),\"!\"").hear("1!");
    // Read before and written after the other one's change: once more.
    std::fs::write(p.d.0.join("R.m"), "R TS ():SERIAL S X=^X S ^T($TR)=X I $TR=0 W \"read!\" R Y\n S ^X=X+1 TC\n W \"restarts \",$O(^T(\"\"),-1),\", now \",^X,\"!\" Q\n").unwrap();
    a.say("D ^R").hear("read!");
    b.say("S ^X=10 W \"set!\"").hear("set!");
    a.say("go on").hear("restarts 1, now 11!");
    b.say("W ^X,\"!\"").hear("11!");
}

#[test]
fn job_numbers() {
    let p = Place::new(&[]);
    let _s = p.server();
    let (mut a, mut b) = (p.talk(), p.talk());
    let (ja, jb) = (a.p.id(), b.p.id());
    a.say("W $J,\"!\"").hear(&format!("{ja}!"));
    b.say("W $J,\"!\"").hear(&format!("{jb}!"));
    b.say(&format!("W $ZGETJPI({ja},\"ISPROCALIVE\"),$ZGETJPI({jb},\"ISPROCALIVE\"),\"!\"")).hear("11!");
    // Somebody stops another program: it says so, and no trap of its own sees it.
    b.say("S $ET=\"W \"\"trap!\"\"\" TS  S ^GONE=1 W \"ready!\"").hear("ready!").say("H 100");
    std::thread::sleep(Duration::from_millis(100));
    a.say(&format!("W $ZSIGPROC({jb},15),\"!\"")).hear("0!");
    b.hear("%YDB-F-FORCEDHALT");
    assert!(!b.since().contains("trap!"));
    assert_eq!(finish(&mut b.p, LONG), 241);
    a.say("W $D(^GONE),\"!\"").hear("0!");
}

/// Whatever a program does when it is killed: its locks are free, its transaction has not happened, and its jobs go on.
/// VistA asks at sign-on how many have the database open.
#[test]
fn how_many() {
    let p = Place::new(&[("P", "P W $$^%PEEKBYNAME(\"node_local.ref_cnt\",\"DEFAULT\"),! Q\nJ J W H .5 G P\nW H 3 Q\nE N $ET S $ET=\"W $EC,! H\" W $$^%PEEKBYNAME(\"x.y\",\"DEFAULT\") Q\n")]);
    assert_eq!(text(&p.run("P")), "1\n");
    assert_eq!(text(&p.run("J^P")), "2\n");
    let mut t = p.talk();
    t.say("W 6*7").hear("42");
    assert_eq!(text(&p.run("P")), "2\n");
    assert_eq!(text(&p.run("E^P")), ",U-NO FIELD x.y OF REGION DEFAULT,\n");
    assert_eq!(t.end(), 0);
}

#[test]
fn a_killed_program() {
    let p = Place::new(&[("K", "K S ^KID=0 F I=1:1:20 H .05 S ^KID=I\n S ^KID=\"done\" Q\n")]);
    let _s = p.server();
    let mut watch = p.talk();
    for (n, last) in ["H 100", "R X", "", "F  S Z=1", "F  S ^Z=$G(^Z)+1", "R X:100", "L +^OTHER", "ZSY \"sleep 3\""].iter().enumerate() {
        watch.say("K ^X,^KID L +^OTHER W \"clean!\"").hear("clean!");
        let mut a = p.talk();
        a.say("J ^K S ^READY=1 L +^X S ^Y=1 TS  S ^X=1,^Y=2 W \"in it!\"").hear("in it!");
        if !last.is_empty() { a.say(last); }
        std::thread::sleep(Duration::from_millis(50));
        watch.say("L +^X:0 W $T,$D(^X),\"!\"").hear("00!");
        a.kill();
        let t = Instant::now();
        watch.say("L +^X:5 W $T,$D(^X),^Y,\"!\"").hear("101!");
        assert!(t.elapsed() < Duration::from_secs(1), "case {n}: {:?}", t.elapsed());
        watch.say("F I=1:1:400 Q:$G(^KID)=\"done\"  H .02").say("W \"the kid is \",$G(^KID),\"!\"").hear("!");
        assert!(watch.since().contains("the kid is done"), "case {n}: {}", watch.since());
        watch.say("L  W \"next!\"").hear("next!");
    }
}

#[test]
fn a_killed_host() {
    let p = Place::new(&[("P", "P S ^N=$G(^N)+1 W ^N,! Q\n")]);
    for round in 1..=3 {
        let mut host = p.talk();
        host.say("S ^N=$G(^N)+1 W \"host!\"").hear("host!");
        let (mut a, mut b) = (p.talk(), p.talk());
        a.say("S ^N=^N+1 W \"a!\"").hear("a!").say("H 100");
        b.say("W \"b!\"").hear("b!");
        host.kill();
        for mut t in [a, b] {
            t.hear("has ended, and this one ends with it");
            assert_eq!(finish(&mut t.p, LONG), 2);
        }
        assert!(p.db().join("m.server").exists(), "a killed process cannot tidy up");
        // The next one opens the database, and everything that was committed is there.
        assert_eq!(text(&p.run("P")), format!("{}\n", 3 * round));
        assert!(!p.db().join("m.server").exists());
    }
}

/// What a killed host has left behind, and what others may have written there.
#[test]
fn stale_files() {
    let p = Place::new(&[("P", "P W \"runs\",! Q\n")]);
    std::fs::create_dir(p.db()).unwrap();
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let key = "0123456789abcdef0123456789abcdef";
    for t in ["", "m", "nonsense\n", &format!("m 1 {key} {key} .\n"), &format!("m {port} {key} {key} .\n"), &format!("m 99999 {key} {key} .\n")] {
        std::fs::write(p.db().join("m.server"), t).unwrap();
        let o = p.run("P");
        assert_eq!((text(&o).as_str(), o.status.code()), ("runs\n", Some(0)), "{t:?}: {}", errors(&o));
    }
}

#[test]
fn ten_at_the_same_moment() {
    let p = Place::new(&[("P", "P S X=$I(^N),^P($J)=X H:X#3=0 .05 W \"ok\" Q\n"), ("N", "N S I=\"\" F N=0:1 S I=$O(^P(I)) Q:I=\"\"\n W ^N,\" \",N,! Q\n")]);
    const ROUNDS: usize = 6;
    for round in 0..ROUNDS {
        // The first time there is no database, later on each round begins with one that somebody just closes or has left.
        let all: Vec<_> = (0..10).map(|_| m(&p.db(), &p.d.0).args(["-run", "P"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap()).collect();
        for c in all {
            let o = c.wait_with_output().unwrap();
            assert_eq!((text(&o).as_str(), o.status.code()), ("ok\n", Some(0)), "round {round}: {}", errors(&o));
        }
    }
    let o = p.run("N");
    let n = 10 * ROUNDS;
    let (sets, jobs) = text(&o).trim().split_once(' ').map(|(a, b)| (a.to_string(), b.parse::<usize>().unwrap())).unwrap();
    assert_eq!(sets, n.to_string());
    // The system may give a process the number of an earlier one, but not often.
    assert!(jobs > n - 5, "{jobs} of {n} job numbers");
}

#[test]
fn exit_codes() {
    let p = Place::new(&[("E", "E H\nSEVEN ZHALT 7\nZERO ZHALT 256\nERR S X=1/0\nBYE W \"x\" Q\n")]);
    let alone = Place::new(&[("E", "E H\nSEVEN ZHALT 7\nZERO ZHALT 256\nERR S X=1/0\nBYE W \"x\" Q\n")]);
    let _s = p.server();
    for e in ["E", "SEVEN^E", "ZERO^E", "ERR^E", "BYE^E", "NO^E", "^NOTHERE", "((("] {
        let (a, b) = (alone.run(e), p.run(e));
        assert_eq!((a.status.code(), text(&a), errors(&a)), (b.status.code(), text(&b), errors(&b)), "{e}");
    }
    assert_eq!(p.run("SEVEN^E").status.code(), Some(7));
}

/// Each program has its own folder, environment and arguments, whoever runs its job.
#[test]
fn what_belongs_to_one_program() {
    let p = Place::new(&[]);
    let _s = p.server();
    for n in ["one", "two"] {
        let d = p.d.0.join(n);
        std::fs::create_dir(&d).unwrap();
        std::fs::write(d.join("W.m"), format!("W W \"{n} \",$ZTRNLNM(\"WHOSE\"),\" \",$ZCMDLINE,\" \",$ZTRNLNM(\"NOBODYS\"),!\n S F=\"out.txt\" O F:NEW U F W \"by {n}\",! C F\n ZSY \"echo $WHOSE; cat out.txt\"\n O \"P\":(COMM=\"echo $WHOSE\":READONLY)::\"PIPE\" U \"P\" R X U 0 W X,! Q\n")).unwrap();
    }
    let all: Vec<_> = ["one", "two"].iter().map(|n| {
        m(&p.db(), &p.d.0.join(n)).env("WHOSE", format!("env-{n}")).args(["-run", "W", "arg", n]).stdout(Stdio::piped()).spawn().unwrap()
    }).collect();
    for (c, n) in all.into_iter().zip(["one", "two"]) {
        let o = c.wait_with_output().unwrap();
        assert_eq!(text(&o), format!("{n} env-{n} arg {n} \nenv-{n}\nby {n}\nenv-{n}\n"));
        assert!(p.d.0.join(n).join("out.txt").exists());
    }
}

#[test]
fn zsystem() {
    let p = Place::new(&[("Z", "Z W \"before\",! ZSY \"echo from the shell; echo trouble >&2; exit 3\" W \"after \",$ZSYSTEM,!\n ZSY \"cat\" R X W \"read \",X,! Q\n")]);
    let _s = p.server();
    let mut c = m(&p.db(), &p.d.0).args(["-run", "Z"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    // Without a terminal the input is the program's, which has read all of it by then; so `cat` finds nothing.
    c.stdin.take().unwrap().write_all(b"line\n").unwrap();
    let o = c.wait_with_output().unwrap();
    assert_eq!(text(&o), "before\nfrom the shell\nafter 3\nread line\n");
    assert_eq!(errors(&o).trim_end(), "trouble");
}

#[test]
fn end_of_input() {
    let p = Place::new(&[("R", "R F  R X Q:$ZEOF  W \"<\",X,\">\"\n W \" end\" Q\n")]);
    let _s = p.server();
    let mut c = m(&p.db(), &p.d.0).args(["-run", "R"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(b"a\nb").unwrap();
    assert_eq!(text(&c.wait_with_output().unwrap()), "<a><b> end\n");
    let mut t = p.talk();
    t.say("W \"here!\"").hear("here!");
    assert_eq!(t.end(), 0);
}

/// 10 MB in each direction, with a reader who begins late, and with one who goes away.
#[test]
fn much_output() {
    let line = "0123456789".repeat(10);
    let p = Place::new(&[
        ("OUT", &format!("OUT F I=1:1:100000 W I,\"{line}\",!\n S ^DONE=1 Q\n")),
        ("IN", "IN S N=0 F  R X Q:$ZEOF  S N=N+$L(X)\n W N Q\n"),
    ]);
    let _s = p.server();
    let c = m(&p.db(), &p.d.0).args(["-run", "OUT"]).stdout(Stdio::piped()).spawn().unwrap();
    std::thread::sleep(Duration::from_millis(500));
    let o = c.wait_with_output().unwrap();
    let want: String = (1..=100000).map(|i| format!("{i}{line}\n")).collect();
    assert!(want.len() > 10_000_000 && text(&o) == want, "{} bytes of {}", o.stdout.len(), want.len());
    let mut c = m(&p.db(), &p.d.0).args(["-run", "IN"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(want.as_bytes()).unwrap();
    assert_eq!(text(&c.wait_with_output().unwrap()), format!("{}\n", want.len() - 100000));
    // A reader who has had enough, like `m ... | head -1`, ends the program and not the server.
    let mut c = m(&p.db(), &p.d.0).args(["-run", "OUT"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    c.stdout.take().unwrap().read_exact(&mut [0; 100]).unwrap();
    assert_ne!(finish(&mut c, LONG), -99);
    assert_eq!(text(&p.run("%EXIT")), "", "the server is still there");
}

// ---- those who are no `m` ----

/// As in wire.rs: it goes up whenever what two programs say to each other changes.
const PROTOCOL: u32 = 2;

/// Port and keys as the host wrote them, the keys as bytes.
fn address(db: &Path) -> (u16, Vec<u8>, Vec<u8>) {
    let t = std::fs::read_to_string(db.join("m.server")).unwrap();
    let f: Vec<&str> = t.split_whitespace().collect();
    let key = |s: &str| (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect::<Vec<u8>>();
    assert_eq!(f[2].len(), 32, "128 bits");
    assert_ne!(f[2], f[3]);
    (f[1].parse().unwrap(), key(f[2]), key(f[3]))
}
/// All that comes back for `b`, until the host hangs up.
fn send(port: u16, b: &[u8], hang_up: bool) -> Vec<u8> {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(LONG)).unwrap();
    let _ = s.write_all(b);
    if hang_up { let _ = s.shutdown(std::net::Shutdown::Write); }
    let mut o = vec![];
    let _ = s.read_to_end(&mut o);
    o
}

#[test]
fn a_wrong_secret() {
    let p = Place::new(&[("P", "P W \"runs\" Q\n")]);
    let _s = p.server();
    let (port, key, host) = address(&p.db());
    let magic = b"m share\n";
    let greeting = |key: &[u8], version: u32| [magic, key, &version.to_le_bytes()[..], &[1]].concat();
    let t = Instant::now();
    let mut wrong = key.clone();
    wrong[15] ^= 1;
    for b in [greeting(&wrong, PROTOCOL), greeting(&host, PROTOCOL), greeting(&[0; 16], PROTOCOL), b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n".to_vec()] {
        assert_eq!(send(port, &b, false), b"", "nobody without the key hears anything");
    }
    assert!(t.elapsed() < Duration::from_secs(2), "closed at once, not after {:?}", t.elapsed());
    // Another version of m gets a reason that it can show.
    let answer = send(port, &greeting(&key, 77), false);
    assert_eq!(answer[..25], [&magic[..], &host, &[1]].concat());
    assert!(String::from_utf8_lossy(&answer[29..]).contains(&format!("speaks protocol {PROTOCOL}, this one 77")));
    assert_eq!(text(&p.run("P")), "runs\n");
}

/// Nothing that comes over the connection stops the host or stays behind in it.
#[test]
fn nonsense_from_a_guest() {
    let p = Place::new(&[("P", "P W \"runs\" Q\n"), ("J", "J S N=0 F I=1:1:99999 S N=N+$ZGETJPI(I,\"ISPROCALIVE\")\n W N Q\n")]);
    let _s = p.server();
    let (port, key, host) = address(&p.db());
    let hello = [&b"m share\n"[..], &key, &PROTOCOL.to_le_bytes(), &[1]].concat();
    let yes = [&b"m share\n"[..], &host, &[0]].concat();
    let frame = |kind: u8, b: &[u8]| [&[kind][..], &(b.len() as u32).to_le_bytes(), b].concat();
    let part = |b: &[u8]| [&(b.len() as u32).to_le_bytes()[..], b].concat();
    let number = |n: i64| part(&n.to_le_bytes());
    // A program without environment or terminal that waits at a prompt, as wire.rs describes it.
    let asks = |sql: i64, query: &[u8], dirs: i64| {
        frame(1, &[number(1), number(0), number(sql), part(query), number(0), part(b""), part(b""), part(b"@>"), number(dirs), part(b""), number(0), number(0), number(0), number(0)].concat())
    };
    let start = |dirs: i64| asks(0, b"", dirs);
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.write_all(&[&hello[..], &start(0)].concat()).unwrap();
    let mut good = vec![0; yes.len() + 1];
    s.read_exact(&mut good).unwrap();
    assert_eq!(good, [&yes[..], &[20]].concat(), "without anything wrong there is output");
    drop(s);
    let huge = [&[1u8][..], &u32::MAX.to_le_bytes()].concat();
    let bad: Vec<Vec<u8>> = vec![
        asks(1, b"", 0), asks(1, b"show tables", 0), asks(1, b"\xFF\xFE", 0), asks(7, b"select", 0), [asks(1, b"show tables", 0), frame(2, b"x")].concat(),
        vec![], huge.clone(), frame(1, b""), frame(1, b"xxxx"), frame(1, &u32::MAX.to_le_bytes()), frame(9, b"abc"), start(-1), start(i64::MAX), start(3),
        [start(0), frame(4, b"1")].concat(), [start(0), frame(5, b"")].concat(), [start(0), frame(99, b"?")].concat(), [start(0), huge].concat(),
        [start(0), frame(2, &vec![b'x'; 2 << 20])].concat(), [start(0), vec![2, 200, 0, 0, 0, b'x']].concat(), [start(0), frame(4, &[7; 8]), frame(5, &[9; 4]), vec![0; 3]].concat(),
    ];
    for b in &bad {
        let a = send(port, &[&hello[..], b].concat(), true);
        // When the host hangs up on what it has not read, the end of its answer may be lost.
        assert!(a.starts_with(&yes) || yes.starts_with(&a), "{}", a.escape_ascii());
    }
    // Random bytes, from a generator that gives the same every time.
    let mut x = 0x2545_f491_4f6c_dd1d_u64;
    let mut random = |n: usize| (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 32) as u8 }).collect::<Vec<u8>>();
    for n in 0..300 {
        let noise = random(1 + n % 97);
        let mut good = [&hello[..], &start(0)].concat();
        match n % 3 {
            0 => good.extend(noise),
            // One byte of a program that would be right.
            1 => { let at = 29 + noise[0] as usize % (good.len() - 29); good[at] ^= noise[noise.len() - 1] | 1 }
            _ => { good.truncate(noise[0] as usize % good.len()) }
        }
        send(port, &good, true);
    }
    assert!(soon(|| text(&p.run("J")) == "1\n"), "jobs are left behind");
    assert_eq!(text(&p.run("P")), "runs\n");
}

// ---- options ----

#[test]
fn server_and_stop() {
    let p = Place::new(&[("P", "P W \"runs\" Q\n")]);
    let stop = |p: &Place| m(&p.db(), &p.d.0).arg("--stop").output().unwrap();
    let o = stop(&p);
    assert_eq!((o.status.code(), errors(&o).contains("there is none")), (Some(2), true), "{}", errors(&o));
    p.run("P");
    let o = stop(&p);
    assert_eq!((o.status.code(), errors(&o).contains("no program has it open")), (Some(2), true), "{}", errors(&o));
    let mut s = p.server();
    let o = m(&p.db(), &p.d.0).arg("--server").output().unwrap();
    assert_eq!((o.status.code(), errors(&o).contains("open already")), (Some(2), true), "{}", errors(&o));
    let load = p.d.0.join("g.zwr");
    std::fs::write(&load, "x\nx\n^A=1\n").unwrap();
    let o = m(&p.db(), &p.d.0).arg("--load-zwr").arg(&load).args(["-run", "P"]).output().unwrap();
    assert_eq!((o.status.code(), errors(&o).contains("only without others")), (Some(2), true), "{}", errors(&o));
    // It ends everybody, whatever he does.
    let (mut a, mut b) = (p.talk(), p.talk());
    a.say("TS  S ^X=1 W \"in!\"").hear("in!").say("F  S Y=1");
    b.say("W \"b!\"").hear("b!");
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(s.stop(), (0, 0));
    for mut t in [a, b] {
        t.hear("%YDB-F-FORCEDHALT");
        assert_eq!(finish(&mut t.p, LONG), 241);
    }
    let mut t = p.talk();
    t.say("W $D(^X),\"!\"").hear("0!");
    // An ordinary program can be stopped as well.
    assert_eq!(stop(&p).status.code(), Some(0));
    assert_eq!(finish(&mut t.p, LONG), 241);
}

/// A host whose own work is done stays for the others.
#[test]
fn a_host_waits() {
    let p = Place::new(&[]);
    let mut host = p.talk();
    host.say("W \"host!\"").hear("host!");
    let mut a = p.talk();
    a.say("W \"a!\"").hear("a!");
    drop(host.keys.take());
    std::thread::sleep(Duration::from_millis(300));
    assert!(host.p.try_wait().unwrap().is_none());
    let mut b = p.talk();
    b.say("S ^B=1 W \"b!\"").hear("b!");
    a.say("W ^B,\"!\"").hear("1!");
    assert_eq!((a.end(), b.end()), (0, 0));
    assert_eq!(finish(&mut host.p, LONG), 0);
}

// ---- all of it together ----

/// Six programs move money and two add it up, all at once; `kill` of them are killed while they do. Returns what CHECK says.
fn bank(moves: usize, kill: usize) -> String {
    let p = Place::new(&[("BANKP", include_str!("BANKP.m"))]);
    let _s = p.server();
    assert!(p.run("SETUP^BANKP").status.success());
    let start = |label: &str, n: usize| m(&p.db(), &p.d.0).args(["-run", &format!("{label}^BANKP"), &n.to_string(), &moves.to_string()]).spawn().unwrap();
    let mut look: Vec<_> = (1..=2).map(|n| start("LOOK", n)).collect();
    let mut all: Vec<_> = (1..=6).map(|n| start("MOVE", n)).collect();
    for c in all.iter_mut().take(kill) {
        std::thread::sleep(Duration::from_millis(150));
        c.kill().unwrap();
    }
    for (n, c) in all.iter_mut().enumerate() { assert!(finish(c, Duration::from_secs(120)) == 0 || n < kill, "mover {n}") }
    std::fs::write(p.d.0.join("END.m"), "END S ^END=1 Q\n").unwrap();
    p.run("END");
    for c in &mut look { assert_eq!(finish(c, LONG), 0) }
    text(&p.run("CHECK^BANKP"))
}

#[test]
fn a_bank_of_programs() {
    let t = bank(1000, 0);
    println!("{t}");
    assert!(t.starts_with("total 8000 moves 6000 bad sums 0 accounts that do not fit the log 0 errors 0\n"), "{t}");
}
#[test]
fn a_bank_whose_programs_are_killed() {
    let t = bank(20000, 4);
    println!("{t}");
    assert!(t.starts_with("total 8000 moves ") && t.contains(" bad sums 0 accounts that do not fit the log 0 errors 0\n"), "{t}");
}
