//! SOCKET devices: TCP servers and clients. A device holds any number of sockets, one of them current. A socket is a thing of its
//! own that can go from one device to another (DETACH, ATTACH) and from a job to the one it starts.

use super::codes;
use super::out::lock;
use super::params::Par;
use super::queue::{Got, Limit, Queue};
use super::state::{Closed, Dev, State};
use crate::session::Env;
use m_value::{MErr, Res, Val};
use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// YottaDB's words when the other side has closed the connection, however it did that.
const RESET: &[u8] = b"1,Connection reset by peer";
const BROKEN: &[u8] = b"1,Broken pipe";
/// Output waits until there is this much, a line ends, or the job reads, waits or leaves the device.
const PACKET: usize = 4096;
/// How often things are looked at that cannot be waited for: new connections and several sockets at once.
const LOOK: Duration = Duration::from_millis(5);

enum End {
    Listening { on: Vec<TcpListener>, port: u16 },
    Connected { s: Arc<TcpStream>, q: Queue, local: SocketAddr, remote: SocketAddr },
}

pub struct Sock {
    handle: Vec<u8>,
    desc: u64,
    end: End,
    how: &'static str,
    /// The listening socket that accepted this one.
    parent: Vec<u8>,
    delims: Vec<Vec<u8>>,
    zff: Vec<u8>,
    trap: bool,
    zdelay: bool,
    sizes: [i64; 2],
    more: Option<i64>,
    /// Arrived and not read yet.
    input: Vec<u8>,
    output: Vec<u8>,
    /// The last thing done with it was a WRITE.
    wrote: bool,
    /// The end was reported; with IOERROR="T" the next READ is an error.
    past: bool,
}

impl Drop for Sock {
    // The thread that reads the connection has a handle of its own, so dropping ours would not close it.
    fn drop(&mut self) { if let End::Connected { s, .. } = &self.end { let _ = s.shutdown(Shutdown::Both); } }
}

fn handle() -> (Vec<u8>, u64) {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let n = COUNT.fetch_add(1, Ordering::Relaxed);
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    (format!("h{secs}{n:03}").into_bytes(), n + 3)
}

/// Reads from a connection. A copy made with `try_clone` would on Windows go to every child process that starts, whoever's it is,
/// and CLOSE would not end the connection before that child does.
struct Ear(Arc<TcpStream>);
impl Read for Ear { fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> { (&*self.0).read(b) } }

/// YottaDB listens with IPv6 and so sees IPv4 callers in this form.
fn mapped(a: &SocketAddr) -> String {
    match a.ip() { IpAddr::V4(v) => v.to_ipv6_mapped().to_string(), IpAddr::V6(v) => v.to_string() }
}

impl Sock {
    fn new(end: End, how: &'static str) -> Sock {
        let (handle, desc) = handle();
        Sock { handle, desc, end, how, parent: vec![], delims: vec![], zff: vec![], trap: false, zdelay: true, sizes: [1024, 131072], more: None,
            input: vec![], output: vec![], wrote: false, past: false }
    }

    fn connected(s: TcpStream, how: &'static str) -> std::io::Result<Sock> {
        // Whoever accepts inherits the listener's setting on some systems.
        s.set_nonblocking(false)?;
        let _ = s.set_nodelay(true);
        let s = Arc::new(s);
        let (local, remote, q) = (s.local_addr()?, s.peer_addr()?, Queue::new(Ear(s.clone())));
        Ok(Sock::new(End::Connected { s, q, local, remote }, how))
    }

    /// Both ends' addresses as this kind of socket shows them.
    fn ends(&self) -> Option<[(String, u16); 2]> {
        let End::Connected { local, remote, .. } = &self.end else { return None };
        let show = |a: &SocketAddr| (if self.how == "ACCEPTED" { mapped(a) } else { a.ip().to_string() }, a.port());
        Some([show(remote), show(local)])
    }

    /// The first new connection, if there is one. It takes over the listener's settings.
    fn accept(&self) -> Option<Sock> {
        let End::Listening { on, .. } = &self.end else { return None };
        let s = on.iter().find_map(|l| l.accept().ok())?.0;
        let mut n = Sock::connected(s, "ACCEPTED").ok()?;
        n.parent = self.handle.clone();
        (n.delims, n.zff, n.trap, n.zdelay, n.sizes, n.more) = (self.delims.clone(), self.zff.clone(), self.trap, self.zdelay, self.sizes, self.more);
        Some(n)
    }

    /// Waits for input, or looks whether there is some.
    fn fetch(&mut self, lim: &Limit) -> Got {
        match &self.end {
            End::Connected { q, .. } => q.take(&mut self.input, lim),
            End::Listening { .. } => loop {
                if lim.stopped() { return Got::Interrupt }
                if lim.over() { return Got::Timeout }
                std::thread::sleep(lim.slice());
            },
        }
    }

    fn send(&mut self) -> std::io::Result<()> {
        if self.output.is_empty() { return Ok(()) }
        let b = std::mem::take(&mut self.output);
        match &mut self.end { End::Connected { s, .. } => (&**s).write_all(&b), End::Listening { .. } => Err(ErrorKind::BrokenPipe.into()) }
    }

    /// Parameters of the socket itself. False: not one of them.
    fn set(&mut self, p: &Par) -> Res<bool> {
        match p.key {
            // Several delimiters stand in one string with ":" between them. Empty ones do not count.
            "DELIMITER" => self.delims = p.bytes().split(|c| *c == b':').filter(|d| !d.is_empty()).map(<[u8]>::to_vec).collect(),
            "NODELIMITER" => self.delims.clear(),
            "IOERROR" => self.trap = p.bytes().first().is_some_and(|c| c.eq_ignore_ascii_case(&b'T')),
            "ZFF" => self.zff = p.bytes(),
            "ZNOFF" => self.zff.clear(),
            "ZDELAY" => self.zdelay = true,
            "ZNODELAY" => self.zdelay = false,
            "ZBFSIZE" => self.sizes[0] = p.int()?,
            "ZIBFSIZE" => self.sizes[1] = p.int()?,
            "MOREREADTIME" => self.more = Some(p.int()?),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The first delimiter in what has arrived: its place and length. The longest wins if several begin at one place.
    fn delimiter(&self) -> Option<(usize, usize)> {
        (0..self.input.len()).find_map(|i| {
            let hit = self.delims.iter().filter(|d| self.input[i..].starts_with(d)).map(Vec::len).max()?;
            Some((i, hit))
        })
    }

    fn show(&self) -> [Vec<u8>; 2] {
        let trap = if self.trap { "TRAP" } else { "NOTRAP" };
        let mut a = [b"=", &self.handle[..], format!(" DESC={} ", self.desc).as_bytes()].concat();
        a.extend(match (&self.end, self.ends()) {
            (End::Listening { port, .. }, _) => format!("LISTENING PASSIVE  {trap}  PORT={port} "),
            (_, Some([r, l])) => format!("CONNECTED ACTIVE  {trap}  REMOTE={}@{} LOCAL={}@{} ", r.0, r.1, l.0, l.1),
            _ => String::new(),
        }.into_bytes());
        let mut b = format!("Z{}DELAY  ZBFSIZE={} ZIBFSIZE={} ", if self.zdelay { "" } else { "NO" }, self.sizes[0], self.sizes[1]).into_bytes();
        if self.delims.is_empty() { b.extend(b"NODELIMITER ") }
        [a, b]
    }

    fn attribute(&self, what: &[u8], sub: Option<i64>) -> Option<Vec<u8>> {
        let flag = |b: bool| if b { "1" } else { "0" }.to_string();
        let ends = self.ends();
        let listening = matches!(self.end, End::Listening { .. });
        Some(match what {
            b"DELIMITER" => match sub {
                Some(i) => return Some(usize::try_from(i).ok().and_then(|i| self.delims.get(i)).cloned().unwrap_or_default()),
                None => self.delims.len().to_string(),
            },
            b"ZFF" => return Some(self.zff.clone()),
            b"SOCKETHANDLE" => return Some(self.handle.clone()),
            b"PARENT" => return Some(self.parent.clone()),
            b"DESCRIPTOR" => self.desc.to_string(),
            b"HOWCREATED" => self.how.into(),
            b"IOERROR" => flag(self.trap),
            b"LOCALADDRESS" => ends.map(|e| e[1].0.clone()).unwrap_or_default(),
            b"LOCALPORT" => match &self.end { End::Listening { port, .. } => port.to_string(), _ => ends.map(|e| e[1].1.to_string()).unwrap_or_default() },
            b"REMOTEADDRESS" => ends.map(|e| e[0].0.clone()).unwrap_or_default(),
            b"REMOTEPORT" => ends.map(|e| e[0].1.to_string()).unwrap_or_default(),
            b"MOREREADTIME" => self.more.map(|n| n.to_string()).unwrap_or_default(),
            b"PROTOCOL" => match &self.end { End::Connected { remote, .. } if self.how != "ACCEPTED" && remote.is_ipv4() => "TCP", _ => "TCP6" }.into(),
            b"STATE" => if listening { "LISTENING" } else { "CONNECTED" }.into(),
            b"INDEX" | b"TLS" => String::new(),
            b"ZBFSIZE" => self.sizes[0].to_string(),
            b"ZIBFSIZE" => self.sizes[1].to_string(),
            b"ZDELAY" => flag(self.zdelay),
            _ => return None,
        }.into_bytes())
    }
}

// ---- addresses ----

/// `[address:]port:TCP`. Whatever stands before the port is the address, which may have colons itself.
fn address(b: &[u8]) -> Res<(String, u16)> {
    let s = String::from_utf8_lossy(b).into_owned();
    let bad = || MErr::new(codes::INVPORTSPEC);
    let (rest, protocol) = s.rsplit_once(':').ok_or_else(bad)?;
    let (host, port) = rest.rsplit_once(':').unwrap_or(("", rest));
    // The system takes sixteen bits of a larger number, and so do we.
    let port = port.parse::<u32>().map_err(|_| bad())? as u16;
    if !protocol.eq_ignore_ascii_case("TCP") { return Err(MErr::with(codes::PROTNOTSUP, protocol)) }
    Ok((host.trim_matches(['[', ']']).to_string(), port))
}

/// Where LISTEN without an address listens. A database without passwords should not be open to the network by accident, so that
/// is this machine only unless M_LISTEN names another address (0.0.0.0 for all of them).
fn listen_address(env: &Env) -> IpAddr {
    env.get("M_LISTEN").and_then(|a| a.to_str()?.trim().parse().ok()).unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
}

fn listen(spec: &[u8], usual: IpAddr, lim: &Limit) -> Res<Option<Sock>> {
    let (host, port) = address(spec)?;
    let ip = if host.is_empty() { usual } else { host.parse().map_err(|_| MErr::new(codes::INVADDRSPEC))? };
    loop {
        match TcpListener::bind((ip, port)) {
            Ok(l) => {
                l.set_nonblocking(true).map_err(|e| codes::sys(&e))?;
                let port = l.local_addr().map_or(port, |a| a.port());
                return Ok(Some(Sock::new(End::Listening { on: vec![l], port }, "LISTEN")));
            }
            // Somebody else has it. YottaDB waits for its turn, without a time limit if there is none.
            Err(e) if matches!(e.kind(), ErrorKind::AddrInUse | ErrorKind::PermissionDenied) => {}
            Err(e) => return Err(MErr { code: codes::SOCKINIT, args: vec![codes::errno(&e).num.to_string().into_bytes(), codes::errno(&e).text.into()] }),
        }
        if !pause(lim)? { return Ok(None) }
    }
}

fn connect(spec: &[u8], lim: &Limit) -> Res<Option<Sock>> {
    let (host, port) = address(spec)?;
    let to: Vec<SocketAddr> = (host.as_str(), port).to_socket_addrs().map_err(|_| MErr::new(codes::GETADDRINFO))?.collect();
    // IPv4 first: a server of ours that listens on one address listens there.
    let mut to = to;
    to.sort_by_key(|a| a.is_ipv6());
    loop {
        for a in &to {
            let left = lim.at.map_or(Duration::from_secs(5), |t| t.saturating_duration_since(Instant::now()));
            // Even with a timeout of 0 one honest attempt is made.
            let wait = left.clamp(Duration::from_millis(250), Duration::from_secs(5));
            if let Ok(s) = TcpStream::connect_timeout(a, wait) {
                return Sock::connected(s, "CONNECT").map(Some).map_err(|e| codes::sys(&e));
            }
        }
        if !pause(lim)? { return Ok(None) }
    }
}

/// Before the next attempt. False: the time is over.
fn pause(lim: &Limit) -> Res<bool> {
    if lim.stopped() { return Err(MErr::new(codes::CTRLC)) }
    if lim.over() { return Ok(false) }
    std::thread::sleep(lim.slice());
    Ok(true)
}

// ---- sockets on their way to another device or job ----

/// YottaDB calls this the socket pool. A process has one there; here all jobs share it, each knowing the handles it put in.
static POOL: Mutex<Option<HashMap<Vec<u8>, Sock>>> = Mutex::new(None);

fn put_away(s: Sock) { lock(&POOL).get_or_insert_default().insert(s.handle.clone(), s); }
fn take_out(handle: &[u8]) -> Option<Sock> { lock(&POOL).as_mut()?.remove(handle) }

/// The handles one job has put into the pool.
#[derive(Default)]
pub struct Pool(Option<Vec<Vec<u8>>>);

impl Pool {
    pub fn add(&mut self, handle: Vec<u8>) { self.0.get_or_insert_default().push(handle) }
    /// ZSHOW "D", from the first DETACH on.
    pub fn show(&self) -> Option<Vec<Vec<u8>>> {
        let all = lock(&POOL);
        let socks: Vec<&Sock> = self.0.as_ref()?.iter().filter_map(|h| all.as_ref()?.get(h)).collect();
        Some(lines(&socks, socks.len().checked_sub(1), true, b""))
    }
}
impl Drop for Pool {
    fn drop(&mut self) { for h in self.0.iter().flatten() { drop(take_out(h)) } }
}

fn lines(socks: &[&Sock], cur: Option<usize>, wrap: bool, exception: &[u8]) -> Vec<Vec<u8>> {
    let wrap = if wrap { "" } else { "NOWRAP " };
    let mut o = vec![format!("OPEN SOCKET {wrap}TOTAL={} CURRENT={} ", socks.len(), cur.map_or(-1, |c| c as i64)).into_bytes()];
    for (i, s) in socks.iter().enumerate() {
        let [a, b] = s.show();
        o.push([format!("        SOCKET[{i}]").as_bytes(), &a].concat());
        o.push([&b"                "[..], &b].concat());
        if s.delims.is_empty() { continue }
        let mut d = b"                DELIMITER ".to_vec();
        for x in &s.delims { m_value::subs::push_literal(&Val::str(x), &mut d); d.push(b' ') }
        o.push(d);
    }
    if !exception.is_empty() { o.push([b"EXCE=\"", exception, b"\""].concat()) }
    o
}

// ---- the device ----

pub struct SocketDev {
    st: State,
    socks: Vec<Sock>,
    cur: usize,
    /// A closed device keeps its kind, width and EXCEPTION for the next OPEN.
    open: bool,
    /// Handles this device has given to the pool since the last look.
    pub detached: Vec<Vec<u8>>,
    /// Where LISTEN without an address listens.
    usual: IpAddr,
}

const NONE: fn() -> MErr = || MErr::new(codes::NOSOCKETINDEV);

impl SocketDev {
    fn empty(env: &Env) -> SocketDev {
        SocketDev { st: State::new(255, 66), socks: vec![], cur: 0, open: true, detached: vec![], usual: listen_address(env) }
    }

    /// None: no time was left for what LISTEN or CONNECT asks for.
    pub fn open(ps: &[Par], env: &Env, lim: &Limit) -> Res<Option<SocketDev>> {
        let mut d = SocketDev::empty(env);
        Ok(d.reopen(ps, lim)?.then_some(d))
    }

    /// The principal device of a job whose INPUT or OUTPUT is `SOCKET:handle`.
    pub fn for_job(handle: &[u8], env: &Env) -> Option<SocketDev> {
        let mut d = SocketDev::empty(env);
        let mut s = take_out(handle)?;
        (s.desc, s.sizes[1]) = (0, 0);
        if let Some([r, _]) = s.ends() { d.st.key = [b"ESTABLISHED|", &s.handle[..], b"|", r.0.as_bytes()].concat() }
        d.st.wrap = false;
        d.st.fine();
        d.socks.push(s);
        Some(d)
    }

    fn now(&mut self) -> Res<&mut Sock> { self.socks.get_mut(self.cur).ok_or_else(NONE) }
    fn index(&self, handle: &[u8]) -> Res<usize> {
        self.socks.iter().position(|s| s.handle == handle).ok_or_else(|| MErr::with(codes::SOCKNOTFND, handle))
    }

    fn key(&mut self, word: &str) {
        let Some(s) = self.socks.get(self.cur) else { return };
        let end = match (&s.end, s.ends()) { (End::Listening { port, .. }, _) => port.to_string(), (_, Some([r, _])) => r.0, _ => String::new() };
        self.st.key = [word.as_bytes(), b"|", &s.handle, b"|", end.as_bytes()].concat();
    }

    /// Makes a socket the current one after all others.
    fn add(&mut self, s: Sock) {
        self.socks.push(s);
        self.cur = self.socks.len() - 1;
    }

    fn remove(&mut self, i: usize) -> Sock {
        let s = self.socks.remove(i);
        if self.cur > i || self.cur == self.socks.len() { self.cur = self.cur.saturating_sub(1) }
        s
    }

    fn accept(&mut self, i: usize) -> bool {
        let Some(s) = self.socks[i].accept() else { return false };
        self.add(s);
        self.key("CONNECT");
        true
    }

    /// LISTEN and CONNECT, on OPEN or USE. False: the time ran out.
    fn create(&mut self, ps: &[Par], lim: &Limit) -> Res<bool> {
        let Some(p) = ps.iter().rev().find(|p| matches!(p.key, "LISTEN" | "ZLISTEN" | "CONNECT")) else { return Ok(true) };
        let name = ps.iter().rev().find(|p| p.key == "ATTACH").map(|p| p.bytes());
        if let Some(n) = &name { if self.index(n).is_ok() { return Err(MErr::with(codes::SOCKETEXIST, &n[..])) } }
        let client = p.key == "CONNECT";
        let Some(mut s) = (if client { connect(&p.bytes(), lim)? } else { listen(&p.bytes(), self.usual, lim)? }) else { return Ok(false) };
        if let Some(n) = name { s.handle = n }
        self.add(s);
        self.key(if client { "ESTABLISHED" } else { "LISTENING" });
        if client { self.st.fine() }
        Ok(true)
    }

    /// Everything but LISTEN and CONNECT.
    fn set(&mut self, p: &Par) -> Res<()> {
        match p.key {
            "WIDTH" => { let w = super::state::positive(p)?; self.st.set_width(w) }
            "LENGTH" => self.st.set_length(p)?,
            "WRAP" => self.st.wrap = true,
            "NOWRAP" => self.st.wrap = false,
            "EXCEPTION" => self.st.exception = p.bytes(),
            _ => if let Some(s) = self.socks.get_mut(self.cur) { s.set(p)?; },
        }
        Ok(())
    }

    // ---- writing ----

    fn put(&mut self, b: &[u8]) -> Res<()> {
        let s = self.now()?;
        s.output.extend_from_slice(b);
        if s.output.len() >= PACKET { self.push(self.cur) } else { Ok(()) }
    }

    /// Hands output to the system. Without IOERROR="T" only $ZA and $DEVICE tell that nobody takes it any more.
    fn push(&mut self, i: usize) -> Res<()> {
        let Some(s) = self.socks.get_mut(i) else { return Ok(()) };
        if s.send().is_ok() { return Ok(()) }
        (self.st.za, self.st.device) = (9, BROKEN.to_vec());
        if s.trap { Err(MErr::with(codes::SOCKWRITE, ",%YDB-I-TEXT, Broken pipe")) } else { Ok(()) }
    }

    /// False: a listening socket, which takes nothing.
    fn writing(&mut self) -> Res<bool> {
        let s = self.now()?;
        s.wrote = true;
        let takes = matches!(s.end, End::Connected { .. });
        self.st.fine();
        if !takes { self.now()?.output.push(0); self.push(self.cur)? }
        Ok(takes)
    }

    /// A line ends with the first delimiter; without one nothing is sent for it.
    fn end_line(&mut self) -> Res<()> {
        let d = self.now()?.delims.first().cloned().unwrap_or_default();
        self.put(&d)?;
        self.st.x = 0;
        self.st.down(1);
        Ok(())
    }

    // ---- reading ----

    fn reading(&mut self) -> Res<()> {
        if self.socks.is_empty() { self.st.za = 9 }
        self.now()?;
        self.push(self.cur)?;
        let s = self.now()?;
        let wrote = std::mem::take(&mut s.wrote);
        if wrote { self.st.x = 0 }
        let s = self.now()?;
        if s.past && s.trap { return Err(MErr::new(codes::IOEOFSOCKET)) }
        Ok(())
    }

    /// Moves the cursor over what a READ got.
    fn passed(&mut self, n: usize, by: &[u8]) {
        self.st.fine();
        self.st.zeof = false;
        self.st.x += n as i64;
        if self.st.wraps() && self.st.x >= self.st.width {
            self.st.down(self.st.x / self.st.width);
            self.st.x %= self.st.width;
        }
        self.st.ended(by);
    }

    /// The other side has closed. What it sent before still counts as read.
    fn closed(&mut self, n: usize) -> Res<()> {
        self.passed(n, b"");
        if n == 0 { self.st.x = 0 }
        (self.st.za, self.st.zeof, self.st.device) = (9, true, RESET.to_vec());
        let s = self.now()?;
        s.past = true;
        if s.trap && !self.st.exception.is_empty() { return Err(MErr::new(codes::IOEOFSOCKET)) }
        Ok(())
    }

    // ---- WRITE /WAIT ----

    /// Waits for a connection or for input on any socket, from the one after the current on.
    fn wait(&mut self, lim: &Limit) -> Res<bool> {
        let now = Limit::new(Some(Duration::ZERO), &lim.stop);
        loop {
            for k in 1..=self.socks.len() {
                let i = (self.cur + k) % self.socks.len();
                if self.accept(i) { return Ok(true) }
                let s = &mut self.socks[i];
                if matches!(s.end, End::Connected { .. }) && (!s.input.is_empty() || matches!(s.fetch(&now), Got::Data | Got::Eof)) {
                    self.cur = i;
                    self.key("READ");
                    return Ok(true);
                }
            }
            if lim.stopped() { return Err(MErr::new(codes::CTRLC)) }
            if lim.over() { self.st.key.clear(); return Ok(false) }
            std::thread::sleep(lim.slice().min(LOOK));
        }
    }

    fn all(&self) -> Vec<&Sock> { self.socks.iter().collect() }
}

impl Dev for SocketDev {
    fn st(&self) -> &State { &self.st }
    fn st_mut(&mut self) -> &mut State { &mut self.st }

    fn reopen(&mut self, ps: &[Par], lim: &Limit) -> Res<bool> {
        if !self.create(ps, lim)? { return Ok(false) }
        self.open = true;
        if !ps.iter().any(|p| matches!(p.key, "LISTEN" | "ZLISTEN")) { self.st.fine() }
        for p in ps { self.set(p)? }
        Ok(true)
    }

    fn use_dev(&mut self, ps: &[Par]) -> Res<()> {
        let lim = Limit::new(None, &Default::default());
        for p in ps {
            match p.key {
                "SOCKET" => {
                    self.push(self.cur)?;
                    self.cur = self.index(&p.bytes())?;
                    // Choosing a listening socket takes a waiting connection, if there is one.
                    if matches!(self.now()?.end, End::Listening { .. }) && !self.accept(self.cur) { self.st.key.clear() }
                }
                "DETACH" => {
                    let i = self.index(&p.bytes())?;
                    self.push(i)?;
                    let s = self.remove(i);
                    self.detached.push(s.handle.clone());
                    put_away(s);
                }
                "ATTACH" if !ps.iter().any(|p| matches!(p.key, "LISTEN" | "ZLISTEN" | "CONNECT")) => {
                    let h = p.bytes();
                    let s = take_out(&h).ok_or_else(|| MErr::with(codes::SOCKNOTFND, h))?;
                    self.add(s);
                }
                "LISTEN" | "ZLISTEN" | "CONNECT" => { self.create(ps, &lim)?; }
                _ => self.set(p)?,
            }
        }
        Ok(())
    }

    fn write(&mut self, mut b: &[u8]) -> Res<()> {
        if !self.writing()? { return Ok(()) }
        while self.st.wraps() && self.st.x + b.len() as i64 > self.st.width {
            let n = (self.st.width - self.st.x).max(0) as usize;
            self.put(&b[..n])?;
            self.end_line()?;
            b = &b[n..];
        }
        self.st.x += b.len() as i64;
        self.put(b)
    }

    fn newline(&mut self) -> Res<()> {
        if !self.writing()? { return Ok(()) }
        self.end_line()?;
        self.push(self.cur)
    }

    /// ZFF, if there is one, and everything goes out.
    fn page(&mut self) -> Res<()> {
        if !self.writing()? { return Ok(()) }
        let f = self.now()?.zff.clone();
        self.put(&f)?;
        (self.st.x, self.st.y) = (0, 0);
        self.push(self.cur)
    }

    fn control(&mut self, name: &[u8], args: &[Val], lim: &Limit) -> Res<Option<bool>> {
        self.flush()?;
        match name.to_ascii_uppercase().as_slice() {
            b"LISTEN" => {
                if !matches!(self.now()?.end, End::Listening { .. }) { return Err(MErr::new(codes::LISTENPASSBND)) }
                self.key("LISTENING");
                Ok(None)
            }
            b"WAIT" => {
                self.now()?;
                let t = args.first().filter(|a| !a.is_empty()).map(seconds).transpose()?;
                self.wait(&Limit::new(t, &lim.stop)).map(|r| t.map(|_| r))
            }
            b"TLS" => Err(MErr::new(codes::TLSDLLNOOPEN)),
            b"ACCEPT" | b"PASS" => Err(MErr::new(codes::LOCALSOCKREQ)),
            _ => Err(MErr::new(codes::INVCTLMNE)),
        }
    }

    /// Ends at a delimiter, after `count` characters, or, without either, with whatever has arrived.
    fn read(&mut self, count: Option<i64>, lim: &Limit) -> Res<(Vec<u8>, bool)> {
        self.reading()?;
        let most = count.map_or(m_value::MAX_STRING, |n| n as usize);
        let any = count.is_none() && self.now()?.delims.is_empty();
        loop {
            let s = self.now()?;
            // Without an end to look for everything that is there counts, also that the other side has closed.
            if any && !s.input.is_empty() {
                let now = Limit::new(Some(Duration::ZERO), &lim.stop);
                while s.input.len() < most && s.fetch(&now) == Got::Data {}
                if s.fetch(&now) == Got::Eof {
                    let got = std::mem::take(&mut s.input);
                    self.closed(got.len())?;
                    return Ok((got, true));
                }
            }
            // A delimiter that is not complete within `count` characters is data.
            let hit = s.delimiter().filter(|(i, d)| i + d <= most);
            let enough = s.input.len() >= most || (any && !s.input.is_empty());
            if hit.is_some() || enough {
                let (n, d) = hit.unwrap_or((s.input.len().min(most), 0));
                let got: Vec<u8> = s.input.drain(..n).collect();
                let by: Vec<u8> = s.input.drain(..d).collect();
                self.passed(n, &by);
                // YottaDB takes a READ without an end in sight for one that ran out of time if it had none.
                let in_time = d > 0 || count.is_some() || lim.at.is_none_or(|_| !lim.over());
                return Ok((got, in_time));
            }
            match s.fetch(lim) {
                Got::Data => {}
                Got::Interrupt => return Err(MErr::new(codes::CTRLC)),
                Got::Eof => {
                    let got = std::mem::take(&mut s.input);
                    self.closed(got.len())?;
                    return Ok((got, true));
                }
                Got::Timeout => {
                    let got = std::mem::take(&mut s.input);
                    self.passed(got.len(), b"");
                    return Ok((got, false));
                }
            }
        }
    }

    fn read_char(&mut self, lim: &Limit) -> Res<(i64, bool)> {
        self.reading()?;
        loop {
            let s = self.now()?;
            if let Some((0, d)) = s.delimiter() {
                let by: Vec<u8> = s.input.drain(..d).collect();
                self.passed(0, &by);
                return Ok((0, true));
            }
            if !s.input.is_empty() {
                let c = s.input.remove(0);
                self.passed(1, b"");
                return Ok((c as i64, true));
            }
            match s.fetch(lim) {
                Got::Data => {}
                Got::Interrupt => return Err(MErr::new(codes::CTRLC)),
                Got::Eof => { self.closed(0)?; return Ok((0, true)) }
                Got::Timeout => { self.passed(0, b""); return Ok((-1, false)) }
            }
        }
    }

    fn flush(&mut self) -> Res<()> { (0..self.socks.len()).try_for_each(|i| self.push(i)) }

    fn close(&mut self, ps: &[Par]) -> Res<Closed> {
        if let Some(p) = ps.iter().rev().find(|p| p.key == "SOCKET") {
            let i = self.index(&p.bytes())?;
            let _ = self.push(i);
            drop(self.remove(i));
            return Ok(Closed::Open);
        }
        let _ = self.flush();
        self.socks.clear();
        let kept = State::new(255, 66);
        self.st = State { width: self.st.width, length: self.st.length, wrap: self.st.wrap, exception: std::mem::take(&mut self.st.exception), ..kept };
        (self.cur, self.open) = (0, false);
        Ok(Closed::Kept)
    }

    fn show(&self) -> Vec<Vec<u8>> {
        if !self.open { return vec![b"CLOSED ".to_vec()] }
        lines(&self.all(), (!self.socks.is_empty()).then_some(self.cur), self.st.wrap, &self.st.exception)
    }

    fn as_socket(&mut self) -> Option<&mut SocketDev> { Some(self) }

    fn socket(&self, what: &[u8], index: Option<i64>, sub: Option<i64>) -> Res<Vec<u8>> {
        match what {
            b"NUMBER" => return Ok(self.socks.len().to_string().into_bytes()),
            b"CURRENTINDEX" => return Ok(self.cur.to_string().into_bytes()),
            _ => {}
        }
        let bad = || MErr::with(codes::ZSOCKETATTR, what);
        // Whether the word exists shows on any socket; without one nothing can be asked anyway.
        if let Some(s) = self.socks.first() { s.attribute(what, None).ok_or_else(bad)?; }
        let s = index.and_then(|i| usize::try_from(i).ok()).and_then(|i| self.socks.get(i));
        Ok(s.and_then(|s| s.attribute(what, sub)).unwrap_or_default())
    }
}

/// A time as M has them: a number, fractions allowed, negative ones count as 0.
fn seconds(v: &Val) -> Res<Duration> {
    let n: f64 = String::from_utf8_lossy(&v.num()?.to_bytes()).parse().unwrap_or(0.0);
    Ok(Duration::try_from_secs_f64(n.max(0.0)).unwrap_or(Duration::from_secs(1 << 30)))
}

/// Device 0 of a job that reads from one place and writes to another, one of them a socket.
pub struct Pair { pub input: Box<dyn Dev>, pub output: Box<dyn Dev> }

impl Dev for Pair {
    fn st(&self) -> &State { self.output.st() }
    fn cut(&self) -> i64 { self.output.cut() }
    fn st_mut(&mut self) -> &mut State { self.output.st_mut() }
    fn st_in(&self) -> &State { self.input.st_in() }
    fn use_dev(&mut self, ps: &[Par]) -> Res<()> { self.input.use_dev(ps)?; self.output.use_dev(ps) }
    fn write(&mut self, b: &[u8]) -> Res<()> { self.output.write(b) }
    fn newline(&mut self) -> Res<()> { self.output.newline() }
    fn page(&mut self) -> Res<()> { self.output.page() }
    fn read(&mut self, count: Option<i64>, lim: &Limit) -> Res<(Vec<u8>, bool)> { self.output.flush()?; self.input.read(count, lim) }
    fn read_char(&mut self, lim: &Limit) -> Res<(i64, bool)> { self.output.flush()?; self.input.read_char(lim) }
    fn flush(&mut self) -> Res<()> { self.output.flush() }
    fn close(&mut self, _: &[Par]) -> Res<Closed> { self.output.close(&[])?; self.input.close(&[])?; Ok(Closed::Kept) }
    fn show(&self) -> Vec<Vec<u8>> {
        // The half that is not a socket is a pair of streams, of which one goes nowhere.
        let is_socket = |l: &[Vec<u8>]| l[0].starts_with(b"OPEN SOCKET");
        let (mut i, mut o) = (self.input.show(), self.output.show());
        if !is_socket(&i) { i.truncate(1) }
        if is_socket(&o) { o[0] = [b"0-out ", &o[0][..]].concat() } else { o.remove(0); }
        i.extend(o);
        i
    }
}

/// `SOCKET:handle` as JOB's INPUT or OUTPUT.
pub fn named(file: &[u8]) -> Option<&[u8]> {
    let n = file.len().min(7);
    file[..n].eq_ignore_ascii_case(b"SOCKET:").then(|| &file[7..])
}
